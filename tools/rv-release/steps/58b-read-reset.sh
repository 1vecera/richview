#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
after 58a-send-reset
load_keys RESET_SINCE
since=$RESET_SINCE
# The mail arrives some seconds after 58a sends it (release 39: eleven). Read the mailbox until it is there, for a bounded time (RV_MAIL_WAIT seconds, polling every
# RV_MAIL_POLL), then make exactly the checks below. A reader that fails is a failure at once, and so is a second mail: neither is worth waiting for.
limit=${RV_MAIL_WAIT:-300}; poll=${RV_MAIL_POLL:-10}
[[ $limit =~ ^[0-9]+$ && $poll =~ ^[0-9]+([.][0-9]+)?$ ]] || die 'RV_MAIL_WAIT is whole seconds and RV_MAIL_POLL is seconds.'
start=$SECONDS
while :; do
  run env -u AWS_ACCESS_KEY_ID -u AWS_SECRET_ACCESS_KEY -u AWS_SESSION_TOKEN uv run "$OPS/read-test-mail.py" 'Reset your RichView password' "$since" > "$HERE/reset-headers.txt"
  if grep -Eq '^found [1-9][0-9]*$' "$HERE/reset-headers.txt" || (( SECONDS - start >= limit )); then break; fi
  printf 'No reset mail yet; reading again in %s s (%s of %s s)\n' "$poll" "$((SECONDS - start))" "$limit" >&2
  sleep "$poll"
done

grep -Eq "^found 1$" "$HERE/reset-headers.txt"
grep -Eiq "^from:.*accounts@richview[.]ai" "$HERE/reset-headers.txt"
for mech in spf dkim dmarc; do grep -Eiq "(^|[^[:alnum:]_])${mech}=pass([^[:alnum:]_]|$)" "$HERE/reset-headers.txt"; done
printf "%s\n" "Read the delivered message headers for the same mail and SPF, DKIM, DMARC."
finish
