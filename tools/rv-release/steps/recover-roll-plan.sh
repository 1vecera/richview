#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
archive_args; require_aws
deploy plan-rollback "$HOSTED_OLD" "${common[@]}" | tee "$HERE/rollback-current.plan"
printf "%s\n" "Read the retained $HOSTED_OLD_CANDIDATE ($HOSTED_OLD) archive and the store compatibility note."
finish
