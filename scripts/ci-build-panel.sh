#!/bin/bash
# Web panel bundled by the CI and release packaging jobs.
set -euo pipefail
sudo apt-get update && sudo apt-get install -y zsh
rustup target add wasm32-unknown-unknown
v=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/version = "\(.*\)"/\1/p')
cargo install --locked wasm-bindgen-cli --version "$v" --root "$HOME/.local/wasm-bindgen-$v"
curl --fail --location --retry 3 --proto '=https' -o "$RUNNER_TEMP/binaryen.tgz" https://github.com/WebAssembly/binaryen/releases/download/version_133/binaryen-version_133-x86_64-linux.tar.gz
echo "2dc9c7813f5375db93d96ead4b78222fcc3e2677bbb832297af4797782a37489  $RUNNER_TEMP/binaryen.tgz" | sha256sum -c -
tar -xzf "$RUNNER_TEMP/binaryen.tgz" -C "$RUNNER_TEMP"
PATH="$RUNNER_TEMP/binaryen-version_133/bin:$PATH" zsh web/build.sh "$RUNNER_TEMP/web-panel"
rm -rf "$RUNNER_TEMP/web-panel/libraries" "$RUNNER_TEMP/web-panel/index.html"
test -s "$RUNNER_TEMP/web-panel/quiet_md_bg.wasm"
