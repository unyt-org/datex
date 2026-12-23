#!/usr/bin/env bash
set -euo pipefail

staged() { git diff --cached --name-only --diff-filter=ACMR -z -- "$@"; }

# No Rust or Cargo files staged, skip
[ "$(staged '*.rs' '*Cargo.toml' '*Cargo.lock' | wc -c)" -gt 0 ] || exit 0

cargo clippy -p datex-core --features "full,allow_unsigned_blocks"

cargo fmt --all

if [ "$(staged '*.rs' | wc -c)" -gt 0 ]; then
  staged '*.rs' | xargs -0 git add --
fi