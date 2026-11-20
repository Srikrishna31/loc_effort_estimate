#!/usr/bin/env bash
# Compile frontend/elm/src/Main.elm (--optimize) to a checked-in
# templates/shared/app.js -- same packaging role as the existing
# templates/shared/table_controls_script.js, not wired into `cargo build`.
# Requires `elm` on PATH (scripts/install-elm-toolchain.sh); never requires
# Node (see ELM_FRONTEND_PLAN.md decision 7).
#
# Usage: scripts/build-elm-assets.sh [--check]
#   --check   Build into a temp file and diff against the committed
#             templates/shared/app.js instead of overwriting it; exits
#             non-zero (and prints the diff) if it's stale. Mirrors
#             scripts/render-diagrams.sh's --check mode for the diagrams.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
elm_dir="$repo_root/frontend/elm"
out_file="$repo_root/templates/shared/app.js"

check_mode=false
if [[ "${1:-}" == "--check" ]]; then
    check_mode=true
fi

if ! command -v elm >/dev/null 2>&1; then
    echo "elm not found on PATH -- run scripts/install-elm-toolchain.sh first" >&2
    echo "(or add .elm-toolchain/bin to PATH if already installed)." >&2
    exit 1
fi

build_target="$out_file"
tmpd=""
if $check_mode; then
    tmpd="$(mktemp -d)"
    trap 'rm -rf "$tmpd"' EXIT
    build_target="$tmpd/app.js"
fi

echo "Compiling frontend/elm/src/Main.elm --optimize -> ${build_target#"$repo_root"/}"
( cd "$elm_dir" && elm make src/Main.elm --optimize --output="$build_target" )

if $check_mode; then
    if diff -q "$out_file" "$build_target" >/dev/null 2>&1; then
        echo "OK: templates/shared/app.js matches frontend/elm/src/."
        exit 0
    else
        echo "STALE: templates/shared/app.js differs from a fresh build of frontend/elm/src/:" >&2
        diff -u "$out_file" "$build_target" >&2 || true
        echo >&2
        echo "Run scripts/build-elm-assets.sh (no --check) and commit the result." >&2
        exit 1
    fi
fi
