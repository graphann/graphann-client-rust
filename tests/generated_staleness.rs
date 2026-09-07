//! Staleness check for `src/generated/mod.rs`.
//!
//! Runs as part of the default `cargo test`, with no external tooling: it
//! re-runs the committed generator in-process against the vendored spec and
//! byte-compares the result with the committed file. It fails if the spec
//! changed without regenerating, or if the generated file was hand-edited.

use std::path::PathBuf;

use graphann_codegen::{generate, spec_path, GENERATED_PATH, REGEN_COMMAND};

fn rust_dir() -> PathBuf {
    // CARGO_MANIFEST_DIR is the SDK crate root in either layout.
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn generated_matches_spec() {
    let root = rust_dir();
    let spec_path = spec_path(&root);
    let generated_path = root.join(GENERATED_PATH);

    let spec = std::fs::read_to_string(&spec_path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", spec_path.display()));
    let committed = std::fs::read_to_string(&generated_path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", generated_path.display()));

    let expected = generate(&spec).expect("generator failed on the vendored spec");

    if committed == expected {
        return;
    }

    // Point at the first divergence so the failure is actionable rather than
    // an 8500-line dump.
    let (line_no, got, want) = committed
        .lines()
        .zip(expected.lines())
        .enumerate()
        .find(|(_, (a, b))| a != b)
        .map(|(i, (a, b))| (i + 1, a.to_string(), b.to_string()))
        .unwrap_or_else(|| {
            (
                committed.lines().count().min(expected.lines().count()) + 1,
                format!("<{} lines total>", committed.lines().count()),
                format!("<{} lines total>", expected.lines().count()),
            )
        });

    panic!(
        "{} is STALE — it does not match {}.\n\
         First difference at line {line_no}:\n  \
         committed: {got}\n  \
         expected:  {want}\n\
         The file was either hand-edited or the spec changed without \
         regenerating.\nFix with: {REGEN_COMMAND}",
        generated_path.display(),
        spec_path.display(),
    );
}

/// The generator must be a pure function of the spec — running it twice on
/// the same input has to produce identical bytes, or the staleness check
/// above would flap.
#[test]
fn generator_is_deterministic() {
    let spec = std::fs::read_to_string(spec_path(&rust_dir())).expect("read spec");
    let first = generate(&spec).expect("first run");
    let second = generate(&spec).expect("second run");
    assert_eq!(
        first, second,
        "generator is not deterministic: two runs on the same spec differ"
    );
}
