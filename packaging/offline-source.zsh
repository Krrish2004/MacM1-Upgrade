#!/bin/zsh -f
# Archive committed project sources with the exact Rust crate sources.
set -euo pipefail
cd "${0:A:h:h}"
[[ -z $(git status --porcelain) ]] || { print -u2 'Commit or set aside pending changes first.'; exit 1; }
mkdir -p dist local-captures
scratch=$(mktemp -d "$PWD/local-captures/offline.XXXXXXXX")
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/m1-air/.cargo"
git archive HEAD | tar -x -C "$scratch/m1-air"
git rev-parse HEAD > "$scratch/m1-air/REVISION"
(
    cd "$scratch/m1-air"
    cargo vendor --locked --versioned-dirs vendor > "$scratch/config.toml"
    mv "$scratch/config.toml" .cargo/config.toml
    CARGO_HOME="$scratch/empty" CARGO_TARGET_DIR="$scratch/target" cargo test --frozen
)
COPYFILE_DISABLE=1 tar -czf "$scratch/source.tar.gz" -C "$scratch" m1-air
mv "$scratch/source.tar.gz" "dist/M1Air-source-$(git rev-parse --short HEAD).tar.gz"
