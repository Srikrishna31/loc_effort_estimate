#!/usr/bin/env bash
# Render every docs/architecture/diagrams/*.mmd source to SVG under
# docs/architecture/diagrams/svg/, via mermaid-cli (mmdc, run through npx so
# no global install is required).
#
# Two fixups are applied on top of plain `mmdc` output, both verified against
# a real headless-Chrome screenshot during development (see
# docs/architecture/ARCHITECTURE.md "Rendering notes"):
#   1. mermaid-config.json disables HTML (<foreignObject>) labels for
#      class/flowchart/er diagrams, so class-core.mmd's node text survives
#      SVG viewers that don't implement inline HTML inside SVG (several
#      common ones don't).
#   2. mmdc's SVG output omits `xml:space="preserve"` on the root <svg>,
#      which some strict SVG rasterizers need to keep the single leading
#      space between wrapped <tspan> words -- without it, wrapped C4/class
#      labels render with words run together. This script patches it in
#      after rendering.
#
# Usage: scripts/render-diagrams.sh [--check]
#   --check   Render into a temp directory and diff against the committed
#             svg/ output instead of overwriting it; exits non-zero (and
#             prints which files differ) if anything is stale. Used by
#             scripts/check-architecture-sync.sh.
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
    npx -y @mermaid-js/mermaid-cli -i "$mmd" -o "$out_svg" -b white -c "$config_file"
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
