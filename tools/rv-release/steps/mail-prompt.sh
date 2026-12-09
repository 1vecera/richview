#!/usr/bin/env bash
set -euo pipefail; set +x +v
export -n RICHVIEW_SMTP_PASSWORD
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
[[ ${RICHVIEW_SMTP_PASSWORD:-} =~ ^[A-Za-z0-9_-]{20,}$ ]] || die 'SMTP credential unavailable'
export RV_SMTP_WINDOW=$$
if promoted_release; then
  go_text hosted >/dev/null
  : "${RV_RELEASE_RESET_ADDRESS:?Configure the approved reset-test mailbox before deployment}"
else exec </dev/tty; fi

substeps=(50a-pause-signup 51-hosted-before 52-outbox-plan 53-outbox 54-update-plan 55-update 56-smtp-plan 57-smtp 58a-send-reset 58b-read-reset 59-hold)
# The write-once marker (attempt-<name>) a substep that changes the host takes before it does, and that its `ok-` key follows (test/mail-window.test.mts checks this list against the steps).
attempt_marker() { case "$1" in 50a-pause-signup) echo pause-signup;; 53-outbox) echo outbox;; 55-update) echo update;; 57-smtp) echo smtp;; 58a-send-reset) echo reset;; esac; }
# A retry after a stop (release 39 stopped at 58b, which no step could be run again from) continues at the first substep the journal does not hold. A stop inside a substep that
# changes the host (its marker, no `ok-` key) is refused: what it changed is unknown until a person has looked. The first run holds nothing, so it runs every substep and skips none.
first=
for n in "${substeps[@]}"; do
  if [[ $(get "ok-$n" 2>/dev/null || true) = yes ]]; then
    [[ -z $first ]] || die "The journal holds ok-$n but not ok-$first before it. Preserve the journal and inspect it before any retry."
    continue
  fi
  marker=$(attempt_marker "$n")
  [[ -z $marker || ! -e "$HERE/attempt-$marker" ]] || die "The mail window stopped inside $n: attempt-$marker is recorded and ok-$n is not. $n may have changed the host, sign-up or mail. Inspect what it did and its output in $HERE, and recover with the recover-* steps; do not run it again."
  [[ -n $first ]] || first=$n
done
if [[ -z $first ]]; then printf 'Every substep of the mail window is already done in the journal.\n'; fi
started=
for n in "${substeps[@]}"; do
  [[ $n != "$first" ]] || started=yes
  if [[ -z $started ]]; then printf 'Skipping %s: the journal holds ok-%s from an earlier run.\n' "$n" "$n"; continue; fi
  if ! promoted_release; then read -r -p "Read the preceding output. Type $n to run it: " answer; test "$answer" = "$n"; fi
  case "$n" in 56-*|57-*) export RICHVIEW_SMTP_PASSWORD;; esac
  bash "$S/$n.sh"
  export -n RICHVIEW_SMTP_PASSWORD
done
