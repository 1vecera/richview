#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
after 33-windows; after 31-downloads; after 00-check-version
go_text public >/dev/null
# Re-read latest after the walk. Its uploaded assets must still match the approved checksum sidecars.
release=$(gh api repos/1vecera/richview/releases/latest)
targets='{}'
for i in "${!RELEASE_PLATFORMS[@]}"; do
  platform=${RELEASE_PLATFORMS[$i]}; name=${ARCHIVE_ASSETS[$i]}
  read -r sha listed extra < "$NEXT/release/$name.sha256"
  [[ $sha =~ ^[0-9a-f]{64}$ && $listed = "$name" && -z $extra ]]
  url="https://github.com/1vecera/richview/releases/download/$TAG/$name"
  asset=$(jq -ce --arg name "$name" --arg url "$url" --arg sha "$sha" '
    [.assets[] | select(.name==$name and .state=="uploaded" and .size>0 and .digest==("sha256:"+$sha) and .browser_download_url==$url)]
    | select(length==1) | first | {url: .browser_download_url, size, sha256: $sha}' <<<"$release")
  targets=$(jq -c --arg platform "$platform" --argjson asset "$asset" '. + {($platform): $asset}' <<<"$targets")
done
file="$HERE/$BINVER.json"
jq -e --arg tag "$TAG" --arg version "$BINVER" --argjson targets "$targets" '
  select(.tag_name==$tag and .draft==false and .prerelease==false and (.published_at|fromdateiso8601)>0
    and .html_url==("https://github.com/1vecera/richview/releases/tag/"+$tag))
  | {schema: 1, version: $version, released_at: .published_at, notes_url: .html_url, targets: $targets}' <<<"$release" > "$file"
# This branch contains only versioned JSON. The site resolves latest through the GitHub release
# pointer, including after recover-latest. A normal fast-forward push protects concurrent writers.
work=$(mktemp -d "$HERE/manifest.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
git init -q -b cli-updates "$work"
ref=refs/heads/cli-updates
remote_ref=$("${pub[@]}" ls-remote "$PUBLIC" "$ref")
if [[ -n $remote_ref ]]; then
  "${pub[@]}" -C "$work" fetch -q --depth=1 "$PUBLIC" "$ref"
  git -C "$work" reset --hard FETCH_HEAD >/dev/null
fi
if [[ -e "$work/$BINVER.json" ]]; then
  cmp "$file" "$work/$BINVER.json"
else
  cp "$file" "$work/$BINVER.json"
  git -C "$work" add -- "$BINVER.json"
  git -C "$work" -c core.hooksPath=/dev/null commit -qm "Publish CLI manifest for $TAG"
  run "${pub[@]}" -C "$work" push --no-follow-tags "$PUBLIC" "HEAD:$ref"
fi
finish
