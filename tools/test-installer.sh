#!/bin/bash
# Exercise the toolchain selection without invoking the installer or downloading Rust.
set -euo pipefail
cd "$(dirname "$0")/.."
fixture=$(mktemp)
trap 'rm -f "$fixture"' EXIT
sed -n '/^rust_ready() {$/,/^}$/p' install.sh > "$fixture"
# shellcheck source=install.sh
source "$fixture"
command -v rust_ready >/dev/null
rustfmt() { return 127; }
rustc() { echo 'rustc 1.88.0 (fixture)'; }
cargo() { echo "cargo $version (fixture)"; }
version=1.88.0
if rust_ready; then exit 1; fi
rustfmt() { echo 'rustfmt fixture'; }
rust_ready
version=1.87.0
if rust_ready; then exit 1; fi
version=1.88.0
rustc() { echo 'rustc 1.87.0 (fixture)'; }
if rust_ready; then exit 1; fi
echo 'Toolchain selection passed'
