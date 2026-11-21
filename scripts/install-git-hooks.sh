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

# Elm checks (see ELM_FRONTEND_IMPLEMENTATION_PLAN.md Phase 0): skipped,
# not failed, when the Elm toolchain isn't on PATH -- a contributor who
# never touches frontend/elm/ must not be forced to install it
# (ELM_FRONTEND_IMPLEMENTATION_PLAN.md Phase 0 exit criteria). CI is the
# real gate for anyone who does touch it but lacks the toolchain locally.
if command -v elm-format >/dev/null 2>&1; then
    if ! elm-format --validate "$repo_root/frontend/elm/src" "$repo_root/frontend/elm/tests"; then
        echo
        echo "Commit blocked: Elm sources are not elm-format-clean (see above)." >&2
        echo "Run: elm-format --yes frontend/elm/src frontend/elm/tests" >&2
        exit 1
    fi
else
    echo "elm-format not found on PATH -- skipping Elm format check" >&2
    echo "(see scripts/install-elm-toolchain.sh)." >&2
fi

# elm-review (frontend/elm/review/): a Node devDependency like elm-test (Phase
# 0 decision -- Node accepted for dev/CI), not the standalone toolchain, and
# it doesn't need the `elm` binary at review time (only `elm-review init`
# does, to pick an elm-version) -- so this gates on node_modules, not PATH.
if [[ -x "$repo_root/frontend/elm/node_modules/.bin/elm-review" ]]; then
    if ! (cd "$repo_root/frontend/elm" && npx elm-review); then
        echo
        echo "Commit blocked: elm-review found issues (see above)." >&2
        echo "Run: (cd frontend/elm && npx elm-review --fix) to auto-fix what it can," >&2
        echo "then handle anything left by hand." >&2
        exit 1
    fi
else
    echo "frontend/elm/node_modules/.bin/elm-review not found -- skipping elm-review check" >&2
    echo "(run 'npm install' in frontend/elm/ to enable)." >&2
fi

if command -v elm >/dev/null 2>&1; then
    if ! "$repo_root/scripts/build-elm-assets.sh" --check; then
        echo
        echo "Commit blocked: templates/shared/app.js is stale (see above)." >&2
        echo "Run: scripts/build-elm-assets.sh" >&2
        exit 1
    fi
else
    echo "elm not found on PATH -- skipping templates/shared/app.js staleness check" >&2
    echo "(see scripts/install-elm-toolchain.sh)." >&2
fi
HOOK
chmod +x "$hook_path"
echo "Installed pre-commit hook at $hook_path"
