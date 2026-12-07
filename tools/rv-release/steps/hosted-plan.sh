# Verify the actual provider plan against the prepared archives and the prior accepted operation before passing its fingerprint to --expect-plan.
check_hosted_plan() {
  local file=$1 expected=$2 base name digest
  digest=$(sed -n '/^{/,/^}/p' "$file" | node --input-type=module -e 'import {readFileSync} from "node:fs"; import {createHash} from "node:crypto"; console.log(createHash("sha256").update(JSON.stringify(JSON.parse(readFileSync(0,"utf8")))).digest("hex"))') || return 1
  [[ $digest = "$expected" ]] || return 1
  name=$(basename "$file")
  case "$name" in staged-outbox.plan) name=outbox.plan;; outbox.plan|update.plan|smtp.plan) ;; *) return 1;; esac
  base="$HOSTED_OLD_JOURNAL/$name"
  sed -n '/^{/,/^}/p' "$file" | jq -se --slurpfile prior <(sed -n '/^{/,/^}/p' "$base") \
    --arg name "$name" --arg stack "$STACK" --arg account "$ACCOUNT" --arg volume "$(get HOSTED_VOLUME)" \
    --arg old "$HOSTED_OLD" --arg oldDigest "$(get OLD_SHA256)" --arg final "$FINAL" --arg digest "$(get H)" \
    --rawfile finding "$HERE/compatibility.txt" '
    length == 1 and ($prior|length) == 1 and (.[0] as $p | $prior[0] as $b |
      ($p|keys) == ($b|keys) and $p.stage == "production" and $p.stack == $stack and $p.account == $account and $p.volume == $volume and
      all(["operation","instance","appHost","reportHost","bucket","ipv4","workerSha256","controllerSha256","deploySha256","changes","keeps"][]; . as $k | $p[$k] != null and $p[$k] == $b[$k]) and
      if $name == "update.plan" then
        $p.operation == "update" and $p.old == {candidate:$old,sha256:$oldDigest} and $p.next.candidate == $final and $p.next.sha256 == $digest and
        ($p.next.path | endswith("/go5-private/richview-x86_64-unknown-linux-gnu.tar.gz")) and
        $p.storeFormat == "hosted-v2" and $p.mailTransport == "outbox" and $p.compatibility == ($finding|rtrimstr("\n")) and
        $p.next.key == ("releases/" + $final + ".tar.gz") and all(["dns","policySha256","templateSha256","journalCommit"][]; . as $k | $p[$k] == $b[$k]) and $p.iamDifference == "none" and $p.configurationDifference == "candidate and archive SHA only"
      else
        $p.operation == "mail-switch" and all(["from","to","smtp","drift","securityGroup","parameters","egressBefore","egressAfter"][]; . as $k | $p[$k] == $b[$k]) and
        if $name == "smtp.plan" then $p.to == "smtp" and $p.release == {candidate:$final,sha256:$digest}
        else $p.to == "outbox" and $p.release == {candidate:$old,sha256:$oldDigest} end
      end)' >/dev/null
}
