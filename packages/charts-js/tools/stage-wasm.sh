#!/usr/bin/env bash
# Copy the staged renderer modules into the npm package being rehearsed.
set -euo pipefail

package="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
charts="${1:-$package/../../dist/charts}"
mkdir -p "$package/dist/wasm"
cp "$charts"/richview_charts{.js,_bg.wasm} "$package/dist/wasm/"
cp "$charts"/svg/richview_charts_svg{.js,_bg.wasm} "$package/dist/wasm/"
cp -R "$charts/fonts" "$package/dist/wasm/"
