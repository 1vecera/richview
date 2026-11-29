#!/usr/bin/env bash
set -euo pipefail
[[ $# == 4 ]] || { echo 'usage: verify-staged.sh SEED KIT SERVER_LOG BINARY_VERSION' >&2; exit 2; }
# The CLI version the release expects (the descriptor's binaryVersion), from the caller: no version is written in this script.
version=$4
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo 'BINARY_VERSION must look like 3.1.0' >&2; exit 2; }
seed=$(cd "$1" && pwd -P)
kit=$(cd "$2" && pwd -P)
server_log=$3
public=$(sed -n 's/^public=//p' "$seed/manifest")
runtime=$(cat "$seed/wasm/RUNTIME")
release=$seed/release
platform=$(uname -s)
case "$platform" in
  Darwin) checksums=(shasum -a 256 -c) ;;
  Linux) checksums=(sha256sum -c) ;;
  *) exit 2 ;;
esac
(cd "$release" && "${checksums[@]}" ./*.sha256) # every archive and every extension

uv run --offline --no-project python -u -m http.server --bind 127.0.0.1 --directory "$release" 0 > "$server_log" 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
port=''
for attempt in {1..20}; do
  port=$(sed -nE 's/^Serving HTTP on 127\.0\.0\.1 port ([0-9]+) .*/\1/p' "$server_log")
  [[ -z "$port" ]] || break
  kill -0 "$server"
  sleep 0.25
done
[[ "$port" =~ ^[0-9]+$ ]]
url=http://127.0.0.1:$port
output=$(sh "$kit/verify-installer.sh" "$seed" --base-url "$url")
printf '%s\n' "$output"
grep -Fx "richview $version (commit ${public:0:10}, runtime $runtime)" <<< "$output"
# The production verifier accepts loopback and checks both installer files and all archive bytes.
if [[ "$platform" == Darwin ]]; then
  assembler="$seed/checkout/scripts/assemble-release.ts"
  [[ -f "$assembler" ]] || assembler="$seed/checkout/scripts/assemble-release.mjs"
  node "$assembler" --verify-published --commit "$public" \
    --installer "$release/install.sh" --windows-installer "$release/install.ps1" --release-url "$url"
fi
