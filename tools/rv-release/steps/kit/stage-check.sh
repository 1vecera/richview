#!/usr/bin/env bash
set -euo pipefail
r=${RV_RELEASE_DIR:?Run through steps/run, which sets RV_RELEASE_DIR}
D=${RV_RELEASE_DESCRIPTOR:?Run through steps/run, which sets RV_RELEASE_DESCRIPTOR}
steps=$(cd "$(dirname "$0")/.." && pwd -P)
source "$steps/assets.sh" # the release's assets, defined once
repo=${RV_RELEASE_REPO:-$(git -C "$r" rev-parse --show-toplevel)}
tag=$(jq -er .tag "$D"); assets_name=$(jq -er .assets "$D"); version=$(jq -er .binaryVersion "$D")
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
cd "$repo"
source ~/tmp/richview-rewrite/env.sh
kit=${RV_CUTOVER_KIT:-$repo/tmp/team/launch/cutover-kit}
rr=${LENOVO_REPO:?Run through the release command}/${r#"$repo"/}
final=$1
short=${final:0:8}
seed=$r/next-$short
public=$(sed -n 's/^public=//p' "$seed/manifest")
mac=richview-aarch64-apple-darwin.tar.gz
linux=richview-x86_64-unknown-linux-gnu.tar.gz
win=richview-x86_64-pc-windows-msvc.tar.gz
# The extensions of macOS and Linux were packaged with their builds; the Windows one is packaged below, from the programs of the Windows build.
mac_vsix=$seed/macos/$(vsix_asset darwin-arm64); linux_vsix=$seed/linux/$(vsix_asset linux-x64); win_vsix=$seed/windows/$(vsix_asset win32-x64)
win_native=$r/windows-$final/public/native
until [[ -s "$r/linux-$short.done" && -s "$seed/windows/$win" && -s "$seed/windows/$win.sha256" && -s "$mac_vsix" && -s "$linux_vsix" ]]; do
  [[ ! -e $r/STOP && $(cat "$r/FINAL") = "$final" ]]; sleep 20
done
[[ ! -e $r/STOP && $(cat "$r/FINAL") = "$final" ]]
digest=$(awk 'NR==1{print $1}' "$seed/windows/$win.sha256")
[[ "$digest" =~ ^[0-9a-f]{64}$ ]]
[[ $(shasum -a 256 "$seed/windows/$win" | cut -d' ' -f1) == "$digest" ]]
# The Windows extension: the platform-independent files of the macOS seed and the three programs the Windows build made, checked against its own list.
if [[ ! -s "$win_vsix" ]]; then
  (cd "$win_native" && shasum -a 256 -c SHA256SUMS)
  bash "$steps/kit/package-vsix.sh" "$seed/checkout" win32-x64 "$win_native" "$win_vsix" > "$r/vsix-windows-$short.log" 2>&1
fi
if [[ ! -d "$seed/release" ]]; then
  bash "$kit/stage-release.sh" "$seed" "$tag" "$seed/macos/$mac" "$seed/linux/$linux" "$seed/windows/$win" > "$r/stage-$short.log" 2>&1
fi
# The three extensions join the archives and installers in the release folder, each with a checksum file in the archives' format.
for target in "${VSIX_TARGETS[@]}"; do
  name=$(vsix_asset "$target")
  case "$target" in darwin-arm64) from=$mac_vsix;; linux-x64) from=$linux_vsix;; win32-x64) from=$win_vsix;; *) exit 2;; esac
  [[ -e "$seed/release/$name" ]] || cp -p "$from" "$seed/release/$name"
  cmp "$from" "$seed/release/$name"
  digest=$(shasum -a 256 "$seed/release/$name" | cut -d' ' -f1)
  [[ -e "$seed/release/$name.sha256" ]] || printf '%s  %s\n' "$digest" "$name" > "$seed/release/$name.sha256"
  [[ $(cat "$seed/release/$name.sha256") == "$digest  $name" ]]
done
# What Lenovo recorded for the Linux extension is the file that arrived.
grep -Fx "$(shasum -a 256 "$linux_vsix" | cut -d' ' -f1)  $(vsix_asset linux-x64)" "$seed/linux/SHA256SUMS" > /dev/null
(
cd "$seed/release"
[[ $(find . -mindepth 1 -maxdepth 1 | wc -l) -eq $ASSET_COUNT ]]
for asset in "${RELEASE_ASSETS[@]}"; do
  test -f "$asset"
  printf '%s\t%s\t%s\n' "$(shasum -a 256 "$asset" | cut -d' ' -f1)" "$(stat -f %z "$asset")" "$asset"
done
for installer in install.sh install.ps1; do
  grep -Fq "release_commit='$public'" "$installer"
  grep -Fq "release_base_url='https://github.com/1vecera/richview/releases/download/$tag'" "$installer"
done
) > "$r/$assets_name"
[[ ! -e $r/STOP && $(cat "$r/FINAL") = "$final" ]]
bash "$steps/kit/verify-staged.sh" "$seed" "$kit" "$r/mac-server-$short.log" "$version" > "$r/verify-macos-$short.log" 2>&1
for attempt in {1..12}; do
  [[ ! -e $r/STOP && $(cat "$r/FINAL") = "$final" ]]
  if rsync --rsync-path="systemd-run --user --scope -p CPUQuota=800% -p MemoryHigh=16G nice -n 19 ionice -c3 rsync" -a --partial "$seed/release/" "lenovo:$rr/next-$short/release/" &&
     rsync --rsync-path="systemd-run --user --scope -p CPUQuota=800% -p MemoryHigh=16G nice -n 19 ionice -c3 rsync" -a --partial "$r/$assets_name" "lenovo:$rr/"; then break; fi
  if [[ $attempt == 12 ]]; then exit 1; fi
  sleep 15
done
[[ ! -e $r/STOP && $(cat "$r/FINAL") = "$final" ]]
ssh -o BatchMode=yes -o ConnectTimeout=10 lenovo "systemd-run --user --scope -p CPUQuota=800% -p MemoryHigh=16G nice -n 19 ionice -c3 bash -s -- '$rr' '$short' '$assets_name' '${kit/#$repo/$LENOVO_REPO}' '$version'" > "$r/verify-linux-$short.log" 2>&1 <<'REMOTE_VERIFY'
set -euo pipefail
rr=$1 short=$2 assets=$3 kit=$4 version=$5
export PATH=$HOME/.local/share/mise/installs/node/26.5.0/bin:$HOME/.local/bin:$PATH
cd "$rr/next-$short/release"
awk -F "\\t" '{print $1 "  " $3}' "$rr/$assets" | sha256sum -c -
bash "$rr/verify-staged.sh" "$rr/next-$short" "$kit" "$rr/linux-server-$short.log" "$version"
REMOTE_VERIFY
rsync --rsync-path="systemd-run --user --scope -p CPUQuota=800% -p MemoryHigh=16G nice -n 19 ionice -c3 rsync" -a --partial "lenovo:$rr/linux-server-$short.log" "$r/"
[[ ! -e $r/STOP && $(cat "$r/FINAL") = "$final" ]]
date > "$r/stage-$short.done"
