#!/usr/bin/env bash
# Import once on Lenovo. A retry must prove the same bundle, tested commit, public history and clean checkout.
set -euo pipefail
kit=$1; incoming=$2; dest=$3; final=$4
[[ $(sed -n 's/^tested=//p' "$incoming/manifest") = "$final" ]]
if [[ ! -e $dest && ! -L $dest ]]; then
  temp=$(mktemp -d "$dest.import.XXXXXX")
  trap 'rm -rf "$temp"' EXIT
  bash "$kit/import-bundle.sh" "$incoming/public.bundle" "$incoming/manifest" "$temp/seed"
  mv -T "$temp/seed" "$dest"
fi
[[ -d $dest && ! -L $dest && ! -L $dest/checkout ]]
cmp "$incoming/manifest" "$dest/manifest"
cmp "$incoming/public.bundle" "$dest/public.bundle"
bash "$kit/check-seed-history.sh" "$dest"
test -z "$(git -C "$dest/checkout" status --porcelain --untracked-files=normal)"
