#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
after 15-seed; load_keys SEED
source "$HOME/tmp/richview-rewrite/env.sh"; test "$(git -C "$NEXT/checkout" rev-parse HEAD)" = "$SEED"
slot="$HOME/tmp/richview-rewrite/locks/heavy-2"; mkdir "$slot"; trap 'rm -f "$slot/holder"; rmdir "$slot"' EXIT
printf '%s macOS release kit %s\n' "$$" "$FINAL" > "$slot/holder"
if promoted_release; then
  test "$(cat "$CARGO_TARGET_DIR/.rv-gate-release")" = "${RV_GATE_HOLDER:?Missing release target reservation}"
else
  read -r -p 'Type SLOT after the release owner has reserved the shared release artifacts through copy: ' slot_go; test "$slot_go" = SLOT
fi
RV_RELEASE_BUILD_PAUSED=1 bash "$KIT/native-build.sh" macos "$NEXT" > "$L/macos-${FINAL:0:8}.log" 2>&1
(cd "$NEXT/wasm" && shasum -a 256 -c SHA256SUMS)
grep -Fx "richview $BINVER (commit ${SEED:0:10}, runtime $(cat "$NEXT/wasm/RUNTIME"))" "$L/macos-${FINAL:0:8}.log"
grep -Fq 'PASS aarch64-apple-darwin archive' "$L/macos-${FINAL:0:8}.log"
# The VS Code extension of this platform, from the editor and worker the build just staged beside it.
vsix="$NEXT/macos/$(vsix_asset darwin-arm64)"; if [[ -e $vsix ]]; then mv "$vsix" "$vsix-prior-$(date +%s)"; fi
bash "$S/kit/package-vsix.sh" "$NEXT/checkout" darwin-arm64 "$NEXT/checkout/packages/vscode/bin" "$vsix" > "$L/vsix-macos-${FINAL:0:8}.log" 2>&1
save RUNTIME "$(cat "$NEXT/wasm/RUNTIME")"
finish
