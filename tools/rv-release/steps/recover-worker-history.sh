#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
test -e "$HERE/attempt-deploy"; wt=$SITEWT
# The receipt comes from the journal, as 90-rollback reads it: `inputs` is what sets $R, and a recovery must not wait on its kit and build checks.
node "$S/worker-change.mjs" inspect "$ROOT" "" "$wt" "" "$FINAL" "$(get R)" "$(get M)" "$OLD_WORKER" "$HERE" "$C"
finish
