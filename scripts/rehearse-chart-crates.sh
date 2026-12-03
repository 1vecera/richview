#!/usr/bin/env bash
# Inspect the chart crates and invoke Cargo's publish checks with uploads disabled.
set -euo pipefail

if (( $# )); then
  echo "Usage: bash scripts/rehearse-chart-crates.sh (dry run only)" >&2
  exit 2
fi
cd "$(git rev-parse --show-toplevel)"
bash scripts/stage-charts.sh
status=0
for crate in richview-chart-spec richview-charts; do
  printf '\nArchive file list for %s\n' "$crate"
  # The chart crate includes locally staged renderer assets in the archive.
  if ! cargo package --locked --allow-dirty --list --package "$crate"; then
    printf 'Cargo could not list the archive. Tracked crate sources for %s\n' "$crate"
    git ls-files -- "crates/$crate"
    status=1
  fi
  printf '\nCargo publish dry run for %s\n' "$crate"
  if ! cargo publish --locked --dry-run --registry crates-io --package "$crate"; then
    printf 'Registry rehearsal blocked for %s. Manifest settings\n' "$crate"
    rg -n '^publish\s*=|path\s*=' "crates/$crate/Cargo.toml" || true
    status=1
  fi
done
exit "$status"
