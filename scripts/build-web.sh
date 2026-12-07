#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
output=target/site
engine="$output/engine"
archive=target/pdfium-8193-wasm.tgz
mkdir -p "$engine"
if [[ ! -f "$archive" ]]; then
  curl --fail --location --retry 3 'https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F8193/pdfium-wasm.tgz' -o "$archive.part"
  mv "$archive.part" "$archive"
fi
echo "52c8ff3dcc065439e3eb39244f25cec554768a4537a882adc42381c23475ade5  $archive" | shasum -a 256 -c -
cargo build --locked --release --target wasm32-unknown-unknown --lib
wasm-bindgen --target no-modules --no-typescript --out-dir "$engine" target/wasm32-unknown-unknown/release/pdf2md.wasm
tar -xzf "$archive" -C "$engine" --strip-components=1 lib/pdfium.js lib/pdfium.wasm
tar -xzf "$archive" -C "$engine" LICENSE licenses
cp site/* "$output/"
npm ci --prefix scripts/mascot --ignore-scripts --no-audit --no-fund
npm run --prefix scripts/mascot build
for package in page-mascot react react-dom scheduler; do
  cp "scripts/mascot/node_modules/$package/LICENSE" "$engine/licenses/$package.txt"
done
touch "$output/.nojekyll"
