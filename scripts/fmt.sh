#!/usr/bin/env bash
set -euo pipefail

staged() { git diff --cached --name-only --diff-filter=ACMR -z -- "$@"; }

# No Rust or Cargo files staged, skip
[ "$(staged '*.rs' '*Cargo.toml' '*Cargo.lock' | wc -c)" -gt 0 ] || exit 0

log="$(mktemp)"
trap 'rm -f "$log"' EXIT

fix() {
  cargo clippy "$@" --fix --allow-dirty --allow-staged --target-dir target/clippy-fix
}

# Check first
lint() {
  local crates crate
  if ! cargo clippy "$@" 2>&1 | tee "$log"; then
    if grep -q '^error\[E' "$log"; then return 1; fi
    fix "$@"
    return
  fi
  crates="$(sed -n 's/.*--fix.* -p \([A-Za-z0-9_-]*\).*to apply.*/\1/p' "$log" | sort -u)"
  for crate in $crates; do
    case "$crate" in
      datex-core) fix -p datex-core --features "full,allow_unsigned_blocks,target_native" ;;
      datex-impls-esp32) fix "$@" ;;
      *) fix -p "$crate" ;;
    esac
  done
}

cargo fmt --all

lint --workspace --exclude datex-impls-esp32 \
  --features "datex-core/full,datex-core/allow_unsigned_blocks"

lint -p datex-impls-esp32 --target riscv32imc-unknown-none-elf \
  --no-default-features --features esp32c3

cargo fmt --all

if [ "$(staged '*.rs' | wc -c)" -gt 0 ]; then
  staged '*.rs' | xargs -0 git add --
fi