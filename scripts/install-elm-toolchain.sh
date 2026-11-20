#!/usr/bin/env bash
# Install pinned, checksum-verified `elm` and `elm-format` binaries into a
# local, gitignored directory -- mirrors the version-pinned spirit of
# rust-toolchain.toml, but as a script rather than a toolchain-manifest
# file, since there is no rustup equivalent for Elm.
#
# Neither binary needs Node (see ELM_FRONTEND_PLAN.md decision 7): both are
# downloaded directly from their projects' GitHub release pages. Only
# `elm-test` (installed separately, via `frontend/elm/package.json`) needs
# Node, and only for dev/CI, never for a plain `cargo build`.
#
# Usage: scripts/install-elm-toolchain.sh
#   Installs into .elm-toolchain/bin/ under the repo root (gitignored).
#   Re-run is a no-op if the pinned versions are already installed there.
#   Add .elm-toolchain/bin to your PATH, e.g.:
#     export PATH="$(git rev-parse --show-toplevel)/.elm-toolchain/bin:$PATH"
set -euo pipefail

# Pinned versions. Bump deliberately, re-verify checksums from each
# project's GitHub releases page, and update the hashes below in the same
# commit -- never trust an unpinned "latest".
ELM_VERSION="0.19.1"
ELM_FORMAT_VERSION="0.8.8"

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
install_dir="$repo_root/.elm-toolchain"
bin_dir="$install_dir/bin"
mkdir -p "$bin_dir"

os="$(uname -s)"
arch="$(uname -m)"

# --- elm compiler: binary-for-<platform>.gz (raw gzip, not a tarball) ---
# No official Linux ARM64 build exists (elm/compiler only ships linux-64,
# mac-64(-ARM), windows-64) -- community builds exist but are out of scope
# for this pinned/checksummed install path; fail loudly with a pointer
# rather than silently installing something unverified.
case "$os-$arch" in
    Linux-x86_64)
        elm_asset="binary-for-linux-64-bit.gz"
        elm_sha256="e44af52bb27f725a973478e589d990a6428e115fe1bb14f03833134d6c0f155c"
        ;;
    Darwin-x86_64)
        elm_asset="binary-for-mac-64-bit.gz"
        elm_sha256="05289f0e3d4f30033487c05e689964c3bb17c0c48012510dbef1df43868545d1"
        ;;
    Darwin-arm64)
        elm_asset="binary-for-mac-64-bit-ARM.gz"
        elm_sha256="552c8300b55dafdf52073b095e7bc6afc1b2ea2a600fbc7654bca8a241e38689"
        ;;
    *)
        echo "No pinned elm $ELM_VERSION binary for $os/$arch." >&2
        echo "elm/compiler only ships linux-64, mac-64(-ARM), windows-64 binaries officially." >&2
        echo "See https://github.com/elm/compiler/releases/tag/$ELM_VERSION" >&2
        echo "(Linux ARM64 contributors: no official build exists; a community" >&2
        echo "build or an x86_64 emulation layer is required, outside this script's scope.)" >&2
        exit 1
        ;;
esac

# --- elm-format: elm-format-<version>-<platform>.tgz (tar.gz archive) ---
case "$os-$arch" in
    Linux-x86_64)
        fmt_asset="elm-format-$ELM_FORMAT_VERSION-linux-x64.tgz"
        fmt_sha256="ee749898a07871e5dcbe7adf77a6c3d95de2fcde2e15de30e4fa7457faf05a71"
        ;;
    Linux-aarch64)
        fmt_asset="elm-format-$ELM_FORMAT_VERSION-linux-aarch64.tgz"
        fmt_sha256="0be0046a81432e6e16340b8093cafa35a454e84956522d53f6a28f815dceac23"
        ;;
    Darwin-x86_64)
        fmt_asset="elm-format-$ELM_FORMAT_VERSION-mac-x64.tgz"
        fmt_sha256="e2a1fcf041ee12fc5d24a99520531e98c28358c8b7e62ecdccb9dd64b51fe084"
        ;;
    Darwin-arm64)
        fmt_asset="elm-format-$ELM_FORMAT_VERSION-mac-arm64.tgz"
        fmt_sha256="230bbf3777191f631bb592dfe85c06ebdcff6f56e8f5ed8b29804f8938961a79"
        ;;
    *)
        echo "No pinned elm-format $ELM_FORMAT_VERSION binary for $os/$arch." >&2
        echo "See https://github.com/avh4/elm-format/releases/tag/$ELM_FORMAT_VERSION" >&2
        exit 1
        ;;
esac

verify_sha256() {
    local file="$1" expected="$2" actual
    actual="$(sha256sum "$file" | cut -d' ' -f1)"
    if [[ "$actual" != "$expected" ]]; then
        echo "Checksum mismatch for $file" >&2
        echo "  expected: $expected" >&2
        echo "  actual:   $actual" >&2
        exit 1
    fi
}

installed_version() {
    local bin="$1"
    [[ -x "$bin" ]] && "$bin" --version 2>/dev/null | head -1 || true
}

# elm-format has no --version flag; its version is the first line of
# --help ("elm-format 0.8.8 ..."), and it exits non-zero for --help too.
installed_elm_format_version() {
    local bin="$1"
    [[ -x "$bin" ]] || return 0
    "$bin" --help 2>/dev/null | head -1 | awk '{print $2}' || true
}

if [[ "$(installed_version "$bin_dir/elm")" == "$ELM_VERSION" ]]; then
    echo "elm $ELM_VERSION already installed at $bin_dir/elm -- skipping."
else
    tmpd="$(mktemp -d)"
    trap 'rm -rf "$tmpd"' EXIT
    echo "Downloading elm $ELM_VERSION ($elm_asset)..."
    curl -fsSL -o "$tmpd/elm.gz" "https://github.com/elm/compiler/releases/download/$ELM_VERSION/$elm_asset"
    verify_sha256 "$tmpd/elm.gz" "$elm_sha256"
    gunzip -c "$tmpd/elm.gz" > "$bin_dir/elm"
    chmod +x "$bin_dir/elm"
    echo "Installed elm $(installed_version "$bin_dir/elm") to $bin_dir/elm"
    rm -rf "$tmpd"
    trap - EXIT
fi

if [[ "$(installed_elm_format_version "$bin_dir/elm-format")" == "$ELM_FORMAT_VERSION" ]]; then
    echo "elm-format $ELM_FORMAT_VERSION already installed at $bin_dir/elm-format -- skipping."
else
    tmpd="$(mktemp -d)"
    trap 'rm -rf "$tmpd"' EXIT
    echo "Downloading elm-format $ELM_FORMAT_VERSION ($fmt_asset)..."
    curl -fsSL -o "$tmpd/elm-format.tgz" "https://github.com/avh4/elm-format/releases/download/$ELM_FORMAT_VERSION/$fmt_asset"
    verify_sha256 "$tmpd/elm-format.tgz" "$fmt_sha256"
    tar -xzf "$tmpd/elm-format.tgz" -C "$tmpd"
    mv "$tmpd/elm-format" "$bin_dir/elm-format"
    chmod +x "$bin_dir/elm-format"
    echo "Installed elm-format $(installed_elm_format_version "$bin_dir/elm-format") to $bin_dir/elm-format"
    rm -rf "$tmpd"
    trap - EXIT
fi

echo
echo "Done. Add this to your shell profile (or run before using elm/elm-format):"
echo "  export PATH=\"$bin_dir:\$PATH\""
