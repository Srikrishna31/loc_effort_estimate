#!/usr/bin/env bash
# Compile the static report's Elm programs (--optimize) to their checked-in
# bundles, without needing `cargo build --features dashboard`:
#   frontend/elm/src/Main.elm      -> templates/shared/app.js        (legacy UI)
#   frontend/elm/src/ReportApp.elm -> templates/shared/report_app.js (modern UI)
# Requires `elm` on PATH (scripts/install-elm-toolchain.sh); never requires
# Node (see ELM_FRONTEND_PLAN.md decision 7).
#
# Usage: scripts/build-elm-assets.sh [--check]
#   --check   Build into a temp dir and diff against the committed bundles
#             instead of overwriting them; exits non-zero (and prints the
#             diff) if any is stale. Line-ending differences are ignored,
#             so a Windows checkout with core.autocrlf=true still passes.
#             Mirrors scripts/render-diagrams.sh's --check mode.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
elm_dir="$repo_root/frontend/elm"

# entry module : output file (relative to templates/shared/)
bundles=(
    "Main:app.js"
    "ReportApp:report_app.js"
)

check_mode=false
if [[ "${1:-}" == "--check" ]]; then
    check_mode=true
fi

if ! command -v elm >/dev/null 2>&1; then
    echo "elm not found on PATH -- run scripts/install-elm-toolchain.sh first" >&2
    echo "(or add .elm-toolchain/bin to PATH if already installed)." >&2
    exit 1
fi

tmpd=""
if $check_mode; then
    tmpd="$(mktemp -d)"
    trap 'rm -rf "$tmpd"' EXIT
fi

stale=false
for bundle in "${bundles[@]}"; do
    entry="${bundle%%:*}"
    out_name="${bundle#*:}"
    out_file="$repo_root/templates/shared/$out_name"
    build_target="$out_file"
    if $check_mode; then
        build_target="$tmpd/$out_name"
    fi

    echo "Compiling frontend/elm/src/$entry.elm --optimize -> ${build_target#"$repo_root"/}"
    ( cd "$elm_dir" && elm make "src/$entry.elm" --optimize --output="$build_target" )

    if $check_mode; then
        if diff -q --strip-trailing-cr "$out_file" "$build_target" >/dev/null 2>&1; then
            echo "OK: templates/shared/$out_name matches frontend/elm/src/."
        else
            echo "STALE: templates/shared/$out_name differs from a fresh build of frontend/elm/src/:" >&2
            diff -u --strip-trailing-cr "$out_file" "$build_target" >&2 || true
            echo >&2
            stale=true
        fi
    fi
done

if $stale; then
    echo "Run scripts/build-elm-assets.sh (no --check) and commit the result." >&2
    exit 1
fi
