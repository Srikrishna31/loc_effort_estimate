#!/usr/bin/env bash
# Render every docs/architecture/diagrams/*.mmd source to SVG under
# docs/architecture/diagrams/svg/, via mermaid-cli (mmdc, run through npx so
# no global install is required).
#
# Mermaid's HTML labels aren't supported by all SVG viewers. The config
# uses SVG text and deterministic IDs; the post-processing preserves
# whitespace in text spans for stricter SVG viewers.
#
# Usage: scripts/render-diagrams.sh [--check]
#   --check   Render into a temp directory and diff against the committed
#             svg/ output instead of overwriting it; exits non-zero (and
#             prints which files differ) if anything is stale.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
diagrams_dir="$repo_root/docs/architecture/diagrams"
svg_dir="$diagrams_dir/svg"
config_file="$diagrams_dir/mermaid-config.json"

check_mode=false
if [[ "${1:-}" == "--check" ]]; then
    check_mode=true
fi

out_dir="$svg_dir"
if $check_mode; then
    out_dir="$(mktemp -d)"
    trap 'rm -rf "$out_dir"' EXIT
fi

shopt -s nullglob
mmd_files=("$diagrams_dir"/*.mmd)
if [[ ${#mmd_files[@]} -eq 0 ]]; then
    echo "No .mmd files found under $diagrams_dir" >&2
    exit 1
fi

for mmd in "${mmd_files[@]}"; do
    name="$(basename "${mmd%.mmd}")"
    out_svg="$out_dir/$name.svg"
    echo "Rendering $name.mmd -> ${out_svg#"$repo_root"/}"
    npx -y @mermaid-js/mermaid-cli@11.17.0 -i "$mmd" -o "$out_svg" -b white -c "$config_file"
    # Patch in xml:space="preserve" on the root <svg> tag if mmdc didn't
    # already add one (see header comment).
    if ! grep -q 'xml:space="preserve"' <<<"$(head -c 2000 "$out_svg")"; then
        python3 - "$out_svg" <<'PYEOF'
import re, sys
path = sys.argv[1]
with open(path) as f:
    data = f.read()
data = re.sub(r"<svg ", '<svg xml:space="preserve" ', data, count=1)
with open(path, "w") as f:
    f.write(data)
PYEOF
    fi
done

if $check_mode; then
    if diff -rq "$svg_dir" "$out_dir" >/tmp/render-diagrams-diff.txt 2>&1; then
        echo "OK: rendered SVGs match the committed svg/ directory."
        exit 0
    else
        echo "STALE: rendered output differs from the committed svg/ directory:" >&2
        cat /tmp/render-diagrams-diff.txt >&2
        echo >&2
        echo "Run scripts/render-diagrams.sh (no --check) and commit the result." >&2
        exit 1
    fi
fi
