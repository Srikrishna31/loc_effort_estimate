#!/usr/bin/env bash
# Fail (non-zero exit) if any source file listed in
# docs/architecture/diagram-manifest.json has changed since its diagram was
# last reviewed, without the corresponding `reviewed_hash` being bumped.
#
# This is the enforcement half of "an edit in a source file should force a
# look at the architecture docs": it doesn't (and can't) check that a
# diagram is *correct*, only that someone has looked at it since the files
# it documents last changed. See docs/architecture/ARCHITECTURE.md
# "Keeping this in sync" for the full policy this implements.
#
# Usage:
#   scripts/check-architecture-sync.sh            Check only; exit 1 and list
#                                                  every stale diagram if any
#                                                  source file's content hash
#                                                  no longer matches.
#   scripts/check-architecture-sync.sh --update    After confirming each
#                                                  listed diagram still
#                                                  matches its sources,
#                                                  recompute and write the
#                                                  current hashes back into
#                                                  the manifest.
#
# Exit codes: 0 = all diagrams current (or --update applied); 1 = stale
# diagram(s) found in check mode; 2 = a listed source file is missing.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"
manifest="docs/architecture/diagram-manifest.json"

mode="check"
if [[ "${1:-}" == "--update" ]]; then
    mode="update"
fi

if [[ ! -f "$manifest" ]]; then
    echo "No manifest at $manifest -- nothing to check." >&2
    exit 0
fi

# Hash a diagram's listed source files the same way they were hashed when
# the manifest was written: concatenate file contents in listed order (cat),
# then sha256sum. Order matters and must match
# docs/architecture/ARCHITECTURE.md's documented recipe.
hash_sources() {
    local files=("$@")
    local missing=0
    for f in "${files[@]}"; do
        if [[ ! -f "$repo_root/$f" ]]; then
            echo "  MISSING source file listed in manifest: $f" >&2
            missing=1
        fi
    done
    if [[ $missing -eq 1 ]]; then
        return 2
    fi
    # Ignore CRLF from Windows checkouts; the manifest records LF text.
    cat "${files[@]}" | sed 's/\r$//' | sha256sum | cut -d' ' -f1
}

stale_count=0
diagram_count=$(python3 -c "import json; print(len(json.load(open('$manifest'))['diagrams']))")

for i in $(seq 0 $((diagram_count - 1))); do
    name=$(python3 -c "import json; print(json.load(open('$manifest'))['diagrams'][$i]['file'])")
    reviewed_hash=$(python3 -c "import json; print(json.load(open('$manifest'))['diagrams'][$i]['reviewed_hash'])")
    mapfile -t sources < <(python3 -c "import json; print('\n'.join(json.load(open('$manifest'))['diagrams'][$i]['sources']))")

    if ! current_hash=$(hash_sources "${sources[@]}"); then
        echo "ERROR: diagram '$name' lists a source file that no longer exists (see above)." >&2
        exit 2
    fi

    if [[ "$current_hash" != "$reviewed_hash" ]]; then
        if [[ "$mode" == "check" ]]; then
            echo "STALE: $name" >&2
            echo "  one or more of its source files changed since this diagram was last reviewed:" >&2
            printf '    %s\n' "${sources[@]}" >&2
            stale_count=$((stale_count + 1))
        else
            echo "Updating reviewed_hash for $name"
            python3 - "$manifest" "$i" "$current_hash" <<'PYEOF'
import json, sys
manifest_path, idx, new_hash = sys.argv[1], int(sys.argv[2]), sys.argv[3]
with open(manifest_path) as f:
    data = json.load(f)
data["diagrams"][idx]["reviewed_hash"] = new_hash
with open(manifest_path, "w") as f:
    json.dump(data, f, indent=2)
    f.write("\n")
PYEOF
        fi
    fi
done

if [[ "$mode" == "check" ]]; then
    if [[ $stale_count -gt 0 ]]; then
        echo >&2
        echo "$stale_count diagram(s) are stale. Review each one against its current" >&2
        echo "source files, update the .mmd (and re-render: scripts/render-diagrams.sh)" >&2
        echo "if the architecture actually changed, then run:" >&2
        echo "  scripts/check-architecture-sync.sh --update" >&2
        echo "to record that the diagram was reviewed." >&2
        exit 1
    fi
    echo "OK: all architecture diagrams are current."
fi
