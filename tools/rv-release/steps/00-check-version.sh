#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
after 00-bind-full
# lib.sh binds BINVER to Cargo.toml at FINAL, the version the CLI prints.
[[ $TAG = "v$BINVER" ]] || die "Release tag $TAG differs from workspace version $BINVER."
finish
