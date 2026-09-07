#!/usr/bin/env bash
#
# Regenerate src/generated/mod.rs from the vendored OpenAPI spec.
#
#   scripts/regenerate.sh            regenerate in place
#   scripts/regenerate.sh --check    verify the committed file is current
#   scripts/regenerate.sh --sync     re-vendor the spec first, then regenerate
#
# --check exits non-zero when the committed file does not match the spec,
# which is the same condition the `generated_matches_spec` test asserts
# during `cargo test`.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$here"

# Upstream spec used by --sync; GRAPHANN_SPEC also overrides generator input.
# Sync the existing standalone or shared schema without creating duplicates.
UPSTREAM_SPEC="${GRAPHANN_SPEC:-$here/../../graphann/api/openapi/spec.yaml}"
SPEC_PATH="api/openapi/spec.yaml"
if [[ ! -f "$SPEC_PATH" && -f "../$SPEC_PATH" ]]; then
    SPEC_PATH="../$SPEC_PATH"
fi

mode="${1:-}"

if [[ "$mode" == "--sync" ]]; then
    if [[ ! -f "$UPSTREAM_SPEC" ]]; then
        echo "error: upstream spec not found at $UPSTREAM_SPEC" >&2
        echo "       set GRAPHANN_SPEC to the server repo's api/openapi/spec.yaml" >&2
        exit 1
    fi
    mkdir -p "$(dirname "$SPEC_PATH")"
    cp "$UPSTREAM_SPEC" "$SPEC_PATH"
    echo "re-vendored $SPEC_PATH from $UPSTREAM_SPEC"
    mode=""
fi

if [[ "$mode" == "--check" ]]; then
    exec cargo run --quiet -p graphann-codegen -- --check
fi

cargo run --quiet -p graphann-codegen
cargo fmt -p graphann-codegen
echo "done. Review the diff, then commit $SPEC_PATH and src/generated/mod.rs together."
