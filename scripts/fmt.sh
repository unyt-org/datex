#!/usr/bin/env bash
set -euo pipefail

staged() { git diff --cached --name-only --diff-filter=ACMR -z -- "$@"; }

# No Rust or Cargo files staged, skip
[ "$(staged '*.rs' '*Cargo.toml' '*Cargo.lock' | wc -c)" -gt 0 ] || exit 0

# Check first, only --fix if there are warnings
lint() {
  cargo clippy "$@" --all-targets -- -D warnings && return 0
  cargo clippy "$@" --all-targets --fix --allow-dirty --allow-staged
}

lint -p datex-core --features "full,allow_unsigned_blocks"
lint --workspace --exclude datex-core --exclude datex-impls-esp32
lint -p datex-impls-esp32 --target riscv32imc-unknown-none-elf \
  --no-default-features --features esp32c3

cargo fmt --all

if [ "$(staged '*.rs' | wc -c)" -gt 0 ]; then
  staged '*.rs' | xargs -0 git add --
fi