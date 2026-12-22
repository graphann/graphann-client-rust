//! Generates `src/generated/mod.rs` from the vendored OpenAPI spec.
//!
//! This crate is the single source of truth for the generated types: the
//! `graphann-codegen` binary writes the file, and the `graphann` crate's
//! `tests/generated_staleness.rs` calls [`generate`] again and byte-compares
//! the result against the committed file. Both paths run the same code, so
//! "regenerated" and "checked" can never diverge.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use schemars::schema::Schema;

/// Portable schema path within a standalone SDK checkout.
pub const SPEC_PATH: &str = "api/openapi/spec.yaml";

/// Resolve an explicit override, the standalone schema, or the shared monorepo schema.
/// Relative `GRAPHANN_SPEC` overrides are resolved from the SDK crate root.
pub fn spec_path(root: &Path) -> PathBuf {
    if let Some(path) = std::env::var_os("GRAPHANN_SPEC").filter(|path| !path.is_empty()) {
        return root.join(path);
    }
    let local = root.join(SPEC_PATH);
    if local.is_file() {
        local
    } else {
        root.join("..").join(SPEC_PATH)
    }
}

/// Path of the generated module, relative to the `rust/` directory.
pub const GENERATED_PATH: &str = "src/generated/mod.rs";
/// Command that regenerates the module.
pub const REGEN_COMMAND: &str = "cargo run -p graphann-codegen";

/// Anything that can go wrong while generating.
#[derive(Debug)]
pub enum Error {
    /// The spec was not valid YAML.
    Yaml(serde_yaml::Error),
    /// The spec was structurally wrong (missing `components.schemas`, ...).
    Spec(String),
    /// A component schema could not be interpreted as JSON Schema.
    Json(serde_json::Error),
    /// typify rejected the schema set.
    Typify(String),
    /// typify emitted a token stream that is not parseable Rust.
    Syn(syn::Error),
    /// rustfmt is missing or rejected the generated source.
    Rustfmt(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Yaml(e) => write!(f, "spec is not valid YAML: {e}"),
            Error::Spec(m) => write!(f, "spec is malformed: {m}"),
            Error::Json(e) => write!(f, "component schema is not valid JSON Schema: {e}"),
            Error::Typify(m) => write!(f, "typify failed: {m}"),
            Error::Syn(e) => write!(f, "generated tokens are not valid Rust: {e}"),
            Error::Rustfmt(m) => write!(f, "rustfmt failed: {m}"),
        }
    }
}

impl std::error::Error for Error {}

/// Render the generated module for `spec_yaml`.
///
/// Pure and deterministic: the same spec text always produces the same
/// output, byte for byte. Schemas are collected into a [`BTreeMap`] so the
/// emission order does not depend on the spec's key order.
pub fn generate(spec_yaml: &str) -> Result<String, Error> {
    let spec: serde_json::Value = serde_yaml::from_str(spec_yaml).map_err(Error::Yaml)?;

    let api_version = spec
        .get("info")
        .and_then(|i| i.get("version"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| Error::Spec("missing `info.version`".to_string()))?;

    let schemas = spec
        .get("components")
        .and_then(|c| c.get("schemas"))
        .ok_or_else(|| Error::Spec("missing `components.schemas`".to_string()))?;

    let mut schemas = schemas.clone();
    drop_wire_defaults(&mut schemas);

    // typify consumes JSON Schema, where sibling definitions live under
    // `#/definitions/`. OpenAPI puts them under `#/components/schemas/`, so
    // retarget every `$ref` before handing the set over.
    let retargeted = serde_json::to_string(&schemas)
        .map_err(Error::Json)?
        .replace("#/components/schemas/", "#/definitions/");
    let schemas: BTreeMap<String, Schema> =
        serde_json::from_str(&retargeted).map_err(Error::Json)?;

    let mut settings = typify::TypeSpaceSettings::default();
    // The hand-written client builds request bodies with struct literals and
    // `..Default::default()`; typify's builder interface would add a second,
    // competing construction style for no gain.
    //
    // `Default` is deliberately NOT added via `with_derive`: typify already
    // emits `impl Default` for every type whose fields are all optional or
    // carry a spec `default:`, and a blanket derive collides with those
    // (and fails outright on enums, which have no `#[default]` variant).
    settings.with_struct_builder(false);

    let mut type_space = typify::TypeSpace::new(&settings);
    type_space
        .add_ref_types(schemas)
        .map_err(|e| Error::Typify(e.to_string()))?;

    let mut parsed: syn::File = syn::parse2(type_space.to_stream()).map_err(Error::Syn)?;
    accept_null_collections(&mut parsed);
    redact_secrets(&mut parsed);
    let body = line_doc_comments(&prettyplease::unparse(&parsed));

    // prettyplease produces valid Rust but not rustfmt's exact layout, and
    // rustfmt cannot be told to skip a file on stable (`ignore` is
    // nightly-only, `#![rustfmt::skip]` is an unstable inner attribute). So
    // canonicalise through rustfmt itself: `cargo fmt --check` and this
    // generator then agree by construction instead of fighting each other.
    //
    // rustfmt is not idempotent in one pass over prettyplease's block doc
    // comments, so iterate to a fixed point — otherwise `cargo fmt` would
    // reformat the file and trip the staleness check.
    let mut current = format!("{}\n{}", header(api_version), body);
    for _ in 0..MAX_FORMAT_PASSES {
        let next = rustfmt(&current)?;
        if next == current {
            return Ok(current);
        }
        current = next;
    }
    Err(Error::Rustfmt(format!(
        "formatting did not stabilise after {MAX_FORMAT_PASSES} passes"
    )))
}

/// Properties whose spec `default:` documents server behaviour for an *absent*
/// field. The server rejects the default value when it is sent explicitly
/// (`fanout`/`novel_only` without `related_to`, a search
/// rule; `apply_later_deletes` on a server that predates it), so they must stay
/// `Option` and be omitted when unset instead of becoming a non-optional field
/// that always serialises.
const UNSET_ONLY_DEFAULTS: &[(&str, &str)] = &[
    ("RestoreBackupRequest", "apply_later_deletes"),
    ("SearchRequest", "fanout"),
    ("SearchRequest", "novel_only"),
];

fn drop_wire_defaults(schemas: &mut serde_json::Value) {
    for (schema, prop) in UNSET_ONLY_DEFAULTS {
        if let Some(p) = schemas
            .get_mut(*schema)
            .and_then(|s| s.get_mut("properties"))
            .and_then(|p| p.get_mut(*prop))
            .and_then(|p| p.as_object_mut())
        {
            p.remove("default");
        }
    }
}

/// The server encodes an unset list or map as `null`, which serde rejects for
/// `Vec` and `HashMap`. Every such field gets the crate's shared deserializer.
fn accept_null_collections(file: &mut syn::File) {
    for item in &mut file.items {
        let syn::Item::Struct(item) = item else {
            continue;
        };
        for field in &mut item.fields {
            let syn::Type::Path(ty) = &field.ty else {
                continue;
            };
            let name = ty.path.segments.last().map(|s| s.ident.to_string());
            if matches!(name.as_deref(), Some("Vec" | "HashMap")) {
                field.attrs.push(syn::parse_quote!(
                    #[serde(deserialize_with = "crate::null::null_as_default")]
                ));
            }
        }
    }
}

/// Fields that hold a secret. `Debug` output prints them as `<redacted>`.
const SECRET_FIELDS: &[&str] = &["api_key", "plaintext"];

/// Replaces the derived `Debug` of each struct with a secret field.
fn redact_secrets(file: &mut syn::File) {
    let mut impls = Vec::new();
    for item in &mut file.items {
        let syn::Item::Struct(item) = item else {
            continue;
        };
        let names: Vec<syn::Ident> = item.fields.iter().filter_map(|f| f.ident.clone()).collect();
        if !names
            .iter()
            .any(|n| SECRET_FIELDS.contains(&n.to_string().as_str()))
        {
            continue;
        }
        for attr in item
            .attrs
            .iter_mut()
            .filter(|a| a.path().is_ident("derive"))
        {
            let derives = attr
                .parse_args_with(
                    syn::punctuated::Punctuated::<syn::Path, syn::Token![,]>::parse_terminated,
                )
                .expect("typify emits a valid derive list");
            let kept = derives.into_iter().filter(|p| !p.is_ident("Debug"));
            *attr = syn::parse_quote!(#[derive(#(#kept),*)]);
        }
        let values = item.fields.iter().filter_map(|field| {
            let name = field.ident.as_ref()?;
            let value: syn::Expr = if !SECRET_FIELDS.contains(&name.to_string().as_str()) {
                syn::parse_quote!(&self.#name)
            } else if is_option(&field.ty) {
                syn::parse_quote!(&self.#name.as_ref().map(|_| "<redacted>"))
            } else {
                syn::parse_quote!(&"<redacted>")
            };
            Some(value)
        });
        let ty = &item.ident;
        let ty_name = ty.to_string();
        let labels = names.iter().map(|n| n.to_string());
        impls.push(syn::parse_quote! {
            impl ::std::fmt::Debug for #ty {
                fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    f.debug_struct(#ty_name)
                        #(.field(#labels, #values))*
                        .finish()
                }
            }
        });
    }
    file.items.extend(impls);
}

fn is_option(ty: &syn::Type) -> bool {
    matches!(ty, syn::Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Option"))
}

/// rustfmt converges on this input in two passes; the cap only exists so a
/// pathological input fails loudly instead of looping forever.
const MAX_FORMAT_PASSES: usize = 8;

/// Rewrite `/** … */` doc comments as `///` lines.
///
/// prettyplease renders multi-line `#[doc]` attributes as block comments,
/// and rustfmt then indents their continuation lines to match the item. Four
/// leading spaces is markdown for an *indented code block*, so rustdoc tries
/// to compile prose from the spec's descriptions as Rust and `cargo test
/// --doc` fails. Line comments carry no such indentation, and rustfmt leaves
/// comment bodies alone (`wrap_comments` is off by default).
fn line_doc_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;

    while let Some(open) = rest.find("/**") {
        let line_start = rest[..open].rfind('\n').map_or(0, |i| i + 1);
        let indent = &rest[line_start..open];
        // Only convert when the block comment starts its own line; anything
        // else is inside an expression and must be left alone.
        if !indent.chars().all(|c| c == ' ' || c == '\t') {
            out.push_str(&rest[..open + 3]);
            rest = &rest[open + 3..];
            continue;
        }
        let Some(close_rel) = rest[open + 3..].find("*/") else {
            break;
        };
        let close = open + 3 + close_rel;

        out.push_str(&rest[..open]);
        for line in rest[open + 3..close].lines() {
            let line = line.trim_end();
            if line.is_empty() {
                out.push_str(indent);
                out.push_str("///\n");
            } else {
                out.push_str(indent);
                out.push_str("/// ");
                out.push_str(line);
                out.push('\n');
            }
        }
        // Drop the newline the closing delimiter sat on, if any.
        rest = rest[close + 2..]
            .strip_prefix('\n')
            .unwrap_or(&rest[close + 2..]);
        // Re-emit the item's own indentation for whatever followed.
        out.push_str(indent);
    }
    out.push_str(rest);
    out
}

fn rustfmt(source: &str) -> Result<String, Error> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let mut child = Command::new("rustfmt")
        .args(["--edition", "2021", "--emit", "stdout", "--quiet"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::Rustfmt(format!("cannot run rustfmt: {e}")))?;

    child
        .stdin
        .take()
        .expect("stdin was piped")
        .write_all(source.as_bytes())
        .map_err(|e| Error::Rustfmt(format!("cannot write to rustfmt: {e}")))?;

    let out = child
        .wait_with_output()
        .map_err(|e| Error::Rustfmt(format!("rustfmt did not complete: {e}")))?;
    if !out.status.success() {
        return Err(Error::Rustfmt(format!(
            "rustfmt exited with {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim(),
        )));
    }
    String::from_utf8(out.stdout).map_err(|e| Error::Rustfmt(format!("rustfmt output: {e}")))
}

fn header(api_version: &str) -> String {
    format!(
        "//! Types for the GraphANN HTTP API, generated from the OpenAPI spec.
//!
//! **This file is generated. Do not hand-edit it.**
//!
//! - Source spec: `{SPEC_PATH}` (GraphANN API v{api_version})
//! - Generator:   `graphann-codegen` (typify), committed under `codegen/`
//! - Command:     `{REGEN_COMMAND}`
//!
//! To change a type, change the spec and regenerate. Hand edits are
//! overwritten by the next run, and the `generated_matches_spec` test in
//! `tests/generated_staleness.rs` fails until the file matches the spec
//! again.
"
    )
}
