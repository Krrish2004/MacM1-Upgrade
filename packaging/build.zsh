#!/bin/zsh -f
# Build from the checkout or the offline source archive. No publication.
set -euo pipefail
cd "${0:A:h:h}"
if [[ -x "$PWD/local-captures/rust/cargo/bin/cargo" ]]; then
    export RUSTUP_HOME="$PWD/local-captures/rust/rustup"
    export CARGO_HOME="$PWD/local-captures/rust/cargo"
    export PATH="$CARGO_HOME/bin:$PATH"
fi
export MACOSX_DEPLOYMENT_TARGET=11.0
if [[ ! -d vendor ]]; then cargo fetch --locked; fi
cargo test --frozen
image=$(cargo run --frozen --bin airbuild -- package | tail -1)
./packaging/smoke.zsh "$image"
mkdir -p dist
name="dist/${image:h:t}"
[[ ! -e $name ]] || exit 1
mv "${image:h}" "$name"
if [[ ! -e dist/current || -L dist/current ]]; then
    ln -sfn "${name:t}" dist/current
fi
print "Image: $name/${image:t}"
print "Preview: ./$name/M1Air/m1-air plan"
