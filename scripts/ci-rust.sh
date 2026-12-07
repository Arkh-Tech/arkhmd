#!/usr/bin/env bash
# CI only: use an explicitly approved numbered release, never a moving channel.
set -euo pipefail
version=${ARKHMD_CI_RUST_TOOLCHAIN:-}
if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo 'Set repository variable ARKHMD_CI_RUST_TOOLCHAIN to the approved rustc X.Y.Z release (see docs/CI.md).' >&2
    exit 2
fi
if [[ -z ${GITHUB_ENV:-} || ! -f "$GITHUB_ENV" ]]; then
    echo 'CI environment file missing; this script is for GitHub Actions runners only.' >&2
    exit 2
fi
rustup toolchain install "$version" --profile minimal --component rustfmt --component clippy
rustup run "$version" rustc --version
printf 'RUSTUP_TOOLCHAIN=%s\n' "$version" >> "$GITHUB_ENV"
