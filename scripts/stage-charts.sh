#!/usr/bin/env bash
# Build the chart-only browser and DOM-free server modules for local consumers.
# Its profile, feature, bindgen and font-staging steps follow stage_chart_runtime and font_staging
# in crates/richview-build/src/main.rs; keep that production recipe authoritative.
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
out=${1:-dist/charts}
target=${CARGO_TARGET_DIR:-target}
mkdir -p "$out/svg"
profile=wasm-site
artifact="$target/wasm32-unknown-unknown/$profile/richview_runtime.wasm"

cargo run --locked -p richview-runtime --no-default-features --features chart --example chart_styles -- --check
cargo build --locked -p richview-runtime --target wasm32-unknown-unknown --profile "$profile" --no-default-features --features chart
wasm-bindgen --target web --out-dir "$out" --out-name richview_charts "$artifact"
cargo run --release --locked -p richview-build --example stage_fonts -- "$out"
mkdir -p crates/richview-charts/assets
cp "$out"/richview_charts{.js,_bg.wasm} crates/richview-charts/assets/
cargo build --locked -p richview-runtime --target wasm32-unknown-unknown --profile "$profile" --no-default-features --features svg
wasm-bindgen --target web --out-dir "$out/svg" --out-name richview_charts_svg "$artifact"
cp fixtures/charts/demo.html "$out/demo.html"

for file in "$out/richview_charts_bg.wasm" "$out/svg/richview_charts_svg_bg.wasm"; do
  printf '%s: %s bytes raw, %s bytes gzip\n' "$file" "$(wc -c < "$file")" "$(gzip -n -9c "$file" | wc -c)"
done
