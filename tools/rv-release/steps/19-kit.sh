#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
after 18-stage; after 00-bind-full
SEED=$(sed -n 's/^public=//p' "$NEXT/manifest")
test "$(git -C "$NEXT/checkout" rev-list --parents -1 HEAD)" = "$SEED $BEFORE"
test "$(git -C "$NEXT/checkout" rev-parse 'HEAD^{tree}')" = "$TREE"
test "$(cat "$L/FINAL")" = "$FINAL"
test "$(head -1 "$NOTES")" = "# RichView ${TAG#v}"
if grep -Eiq '^(#+[[:space:]]+slides([[:space:].]|$)|\*\*slides[. :]?\*\*)' "$NOTES"; then die 'Release notes still feature slides. Return to notes owner.'; fi
test -s "$L/stage-${FINAL:0:8}.done"
for os in macos linux; do grep -Fq "richview $BINVER (commit ${SEED:0:10}, runtime $(cat "$NEXT/wasm/RUNTIME"))" "$L/verify-$os-${FINAL:0:8}.log"; grep -Fq 'PASS installer, CLI, worker protocol and uninstall' "$L/verify-$os-${FINAL:0:8}.log"; done
( cd "$NEXT/release"; test "$(ls -1A | wc -l | tr -d ' ')" = "$ASSET_COUNT"; for i in "${!RELEASE_PLATFORMS[@]}"; do os=${RELEASE_PLATFORMS[$i]}; n=${ARCHIVE_ASSETS[$i]}; shasum -a 256 -c "$n.sha256"; test "$(tar -xOzf "$n" ./BUILD)" = "$(printf 'commit=%s\nplatform=%s' "$SEED" "$os")"; done
for n in "${VSIX_ASSETS[@]}"; do shasum -a 256 -c "$n.sha256"; done
for i in install.sh install.ps1; do grep -Fq "release_commit='$SEED'" "$i"; grep -Fq "release_base_url='https://github.com/1vecera/richview/releases/download/$TAG'" "$i"; done
for i in *; do printf '%s\t%s\t%s\n' "$(hashfile "$i")" "$(stat -f %z "$i")" "$i"; done ) > "$HERE/kit-verification.log"
tail -"$ASSET_COUNT" "$HERE/kit-verification.log" | LC_ALL=C sort -k3,3 > "$HERE/stage.tsv"
# The three extensions: target, version, programs, the worker of each archive, and the files that do not depend on the platform.
vsix_args=(); for i in "${!VSIX_TARGETS[@]}"; do vsix_args+=(--target "${VSIX_TARGETS[$i]}:${ARCHIVE_ASSETS[$i]}:${VSIX_ASSETS[$i]}"); done
repository=https://github.com/${PUBLIC#git@github.com:}
node "$S/kit/verify-vsix.mjs" --release "$NEXT/release" --checkout "$NEXT/checkout" --version "$BINVER" --repository "${repository%.git}" "${vsix_args[@]}" | tee "$HERE/vsix-verification.log"
LC_ALL=C sort -k3,3 "$ASSET_LIST" | cmp - "$HERE/stage.tsv"
cat "$HERE/stage.tsv" "$NOTES"
if promoted_release; then
  node "$S/windows/cost.mjs" "$WIN" public > "$HERE/projected-public-walk.json"
else
  read -r -p "After reviewing final release notes, site claims and the $ASSET_COUNT assets, type the public seed: " confirmation
  test "$confirmation" = "$SEED"
fi
save ASSETS_HASH "$(hashfile "$HERE/stage.tsv")"; save NOTES_HASH "$(hashfile "$NOTES")"
finish
