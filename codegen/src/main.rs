//! Writes `src/generated/mod.rs` from the vendored OpenAPI spec.
//!
//! Run from the `rust/` directory (or anywhere in the workspace):
//!
//! ```text
//! cargo run -p graphann-codegen
//! ```
//!
//! Pass `--check` to verify the committed file is up to date without
//! writing anything; it exits non-zero on any difference.

use std::path::PathBuf;
use std::process::ExitCode;

use graphann_codegen::{generate, spec_path, GENERATED_PATH, REGEN_COMMAND};

fn main() -> ExitCode {
    let check_only = std::env::args().any(|a| a == "--check");

    // The codegen crate is directly below the SDK root in either layout.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("codegen/ always has a parent")
        .to_path_buf();
    let spec_path = spec_path(&root);
    let out_path = root.join(GENERATED_PATH);

    let spec = match std::fs::read_to_string(&spec_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {}: {e}", spec_path.display());
            return ExitCode::FAILURE;
        }
    };

    let rendered = match generate(&spec) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    if check_only {
        let current = std::fs::read_to_string(&out_path).unwrap_or_default();
        if current == rendered {
            println!("up to date: {}", out_path.display());
            return ExitCode::SUCCESS;
        }
        eprintln!(
            "STALE: {} does not match {}.\n\
             It was either hand-edited or the spec changed without regenerating.\n\
             Fix with: {REGEN_COMMAND}",
            out_path.display(),
            spec_path.display(),
        );
        return ExitCode::FAILURE;
    }

    if let Err(e) = std::fs::write(&out_path, &rendered) {
        eprintln!("error: cannot write {}: {e}", out_path.display());
        return ExitCode::FAILURE;
    }
    println!(
        "wrote {} ({} lines) from {}",
        out_path.display(),
        rendered.lines().count(),
        spec_path.display(),
    );
    ExitCode::SUCCESS
}
