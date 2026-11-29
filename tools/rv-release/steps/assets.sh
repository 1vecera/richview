#!/usr/bin/env bash
# shellcheck disable=SC2034 # These names are read by the steps that source this file.
# The assets of a release, defined here and nowhere else: the two installers, an archive of the command line tools for each platform, the
# VS Code extension (VSIX) for each platform, and a checksum file for every archive and every VSIX. The steps that stage, check, publish and
# download the assets read this list and take their counts from it, so an asset is added or removed in one place. lib.sh sources it; the
# scripts that do not source lib.sh (kit/stage-check.sh) source it themselves.
RELEASE_PLATFORMS=(aarch64-apple-darwin x86_64-unknown-linux-gnu x86_64-pc-windows-msvc)
# The extension's target for each platform above, in the same order (the names vsce and the VS Code Marketplace use).
VSIX_TARGETS=(darwin-arm64 linux-x64 win32-x64)
INSTALLER_ASSETS=(install.sh install.ps1)
ARCHIVE_ASSETS=(); VSIX_ASSETS=()
for _platform in "${RELEASE_PLATFORMS[@]}"; do ARCHIVE_ASSETS+=("richview-$_platform.tar.gz"); done
for _target in "${VSIX_TARGETS[@]}"; do VSIX_ASSETS+=("richview-vscode-$_target.vsix"); done
RELEASE_ASSETS=("${INSTALLER_ASSETS[@]}")
for _asset in "${ARCHIVE_ASSETS[@]}" "${VSIX_ASSETS[@]}"; do RELEASE_ASSETS+=("$_asset" "$_asset.sha256"); done
unset _platform _target _asset
ASSET_COUNT=${#RELEASE_ASSETS[@]}
# The extension asset for a target: `vsix_asset linux-x64` prints richview-vscode-linux-x64.vsix.
vsix_asset() { printf 'richview-vscode-%s.vsix' "$1"; }
