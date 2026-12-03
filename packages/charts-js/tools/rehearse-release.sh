#!/usr/bin/env bash
# Build the local npm archive and check its actual export map and declaration files.
set -euo pipefail

if (( $# )); then
  echo "Usage: npm run rehearse (local archive only)" >&2
  exit 2
fi
root="$(git rev-parse --show-toplevel)"
mkdir -p "$root/tmp"
output="$(mktemp -d "$root/tmp/charts-npm.XXXXXXXX")"

bash "$root/scripts/stage-charts.sh"
cd "$root/packages/charts-js"
export npm_config_ignore_scripts=true
npm ci --no-audit --no-fund
npm test
npm run stage:wasm
npm pack --pack-destination "$output"
archives=("$output"/*.tgz)
if [[ ${#archives[@]} -ne 1 || ! -f "${archives[0]}" ]]; then
  echo "Expected one local npm archive in $output" >&2
  exit 1
fi
npm exec --yes --package=publint@0.3.25 -- publint --strict "${archives[0]}"
npm exec --yes --package=@arethetypeswrong/cli@0.18.5 -- attw --profile esm-only "${archives[0]}"
printf 'Archive contents for %s\n' "${archives[0]}"
tar -tzf "${archives[0]}"
