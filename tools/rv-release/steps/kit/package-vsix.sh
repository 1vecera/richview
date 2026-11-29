#!/usr/bin/env bash
set -euo pipefail
# Package the VS Code extension of one target. The same script packages all three, so the three extensions are made the same way:
# a checkout whose build staged the extension (dist/, web/, notices, font licenses, syntaxes, snippets) supplies everything that does
# not depend on the platform, a folder of native programs supplies the two that do (the editor and the SQL worker, .exe for Windows),
# and vsce zips them with the target's name. Nothing is published or signed in; the output is a file and nothing else.
[[ $# == 4 ]] || { echo 'usage: package-vsix.sh CHECKOUT TARGET BIN_DIR OUTPUT.vsix' >&2; exit 2; }
checkout=$(cd "$1" && pwd -P); target=$2; bin=$(cd "$3" && pwd -P); out=$4
case "$target" in darwin-arm64|linux-x64|win32-x64) ;; *) echo "unknown extension target: $target" >&2; exit 2;; esac
[[ $out == *.vsix ]] || { echo 'the output must end in .vsix' >&2; exit 2; }
ext=; [[ $target == win32-x64 ]] && ext=.exe
extension=$checkout/packages/vscode
vsce=$checkout/node_modules/.bin/vsce
[[ -x $vsce ]] || { echo "vsce is not installed in $checkout (npm ci)" >&2; exit 1; }
for file in dist/extension.js dist/THIRD-PARTY-NOTICES.txt dist/THIRD-PARTY-NOTICES-ALL.txt web/richview_runtime.js web/richview_runtime_bg.wasm web/richview_runtime_bg.wasm.gz font-licenses package.json; do
  [[ -e $extension/$file ]] || { echo "the build staged no $file in $extension" >&2; exit 1; }
done
for program in "richview-editor$ext" "richview-sql-worker$ext"; do
  [[ -s $bin/$program ]] || { echo "missing native program $bin/$program" >&2; exit 1; }
done
[[ ! -e $out ]] || { echo "refusing to overwrite $out" >&2; exit 1; }
mkdir -p "$(dirname "$out")"
work=$(mktemp -d "${TMPDIR:-/tmp}/richview-vsix.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir "$work/extension" "$work/extension/bin"
# Everything staged except what depends on the platform (bin/), what a build leaves beside it (node_modules, earlier packages).
rsync -a --exclude=/node_modules --exclude=/bin --exclude='/*.vsix' "$extension/" "$work/extension/"
cp -p "$bin/richview-editor$ext" "$bin/richview-sql-worker$ext" "$work/extension/bin/"
(cd "$work/extension" && "$vsce" package --no-dependencies --target "$target" --out "$work/package.vsix") > "$work/vsce.log" 2>&1 || { cat "$work/vsce.log" >&2; exit 1; }
[[ -s $work/package.vsix ]]
mv "$work/package.vsix" "$out"
printf 'packaged %s for %s\n' "$out" "$target"
