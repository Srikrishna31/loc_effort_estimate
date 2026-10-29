#!/usr/bin/env bash
# Install this repo's pre-commit hook, which runs
# scripts/check-architecture-sync.sh against staged + already-committed
# changes before allowing a commit. One-time, local, opt-in: `git clone`
# doesn't run this automatically (plain Git has no mechanism to), so each
# contributor (or CI, separately) runs it once.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
hook_path="$repo_root/.git/hooks/pre-commit"

if [[ ! -d "$repo_root/.git" ]]; then
    echo "No .git directory at $repo_root -- are you in the repo root?" >&2
    exit 1
fi

cat > "$hook_path" <<'HOOK'
#!/usr/bin/env bash
# Installed by scripts/install-git-hooks.sh -- see
# docs/architecture/ARCHITECTURE.md "Keeping this in sync".
set -euo pipefail
repo_root="$(git rev-parse --show-toplevel)"
if ! "$repo_root/scripts/check-architecture-sync.sh"; then
    echo
    echo "Commit blocked: architecture diagrams are stale (see above)." >&2
    echo "Either update the diagrams and re-run 'scripts/check-architecture-sync.sh --update'," >&2
    echo "or, if this change genuinely doesn't affect the architecture, run:" >&2
    echo "  git commit --no-verify" >&2
    exit 1
fi
HOOK
chmod +x "$hook_path"
echo "Installed pre-commit hook at $hook_path"
