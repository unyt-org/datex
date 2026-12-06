# #!/usr/bin/env bash
# set -euo pipefail

# # cargo fix
# cargo fix \
#   -p datex-core \
#   --features "full,allow_unsigned_blocks" \
#   --allow-dirty \
#   --allow-staged

# # clippy fix
# cargo clippy \
#   -p datex-core \
#   --features "full,allow_unsigned_blocks" \
#   --fix \
#   --allow-dirty \
#   --allow-staged

# cargo clippy \
#   --workspace \
#   --exclude datex-core \
#   --exclude datex-impls-esp32 \
#   --fix \
#   --allow-dirty

# cargo clippy \
#   -p datex-impls-esp32 \
#   --target riscv32imc-unknown-none-elf \
#   --no-default-features --features esp32c3 \
#   --fix \
#   --allow-dirty

# # cargo fmt
# cargo fmt --all

# # commit changes
# # git commit -a -m "fmt"