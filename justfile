# 32-bit MCU target. Proofs depend only on the pointer width,
# so this one target covers all 32-bit MCUs.
mcu := "thumbv7em-none-eabihf"

# List the recipes
default:
    @just --list

# Normal builds (specs erased) for the host and the MCU
build:
    cargo build
    cargo build --target {{mcu}}

# Runtime tests (normal Rust, no Creusot)
test:
    cargo test

# Proofs for 32-bit (MCU)
prove-32:
    rm -rf target/creusot
    cargo creusot --erasure-check=no -- --target {{mcu}}

# Proofs for 64-bit (host), with the cross-crate erasure check
prove-64:
    cargo creusot --only=coma > /dev/null 2>&1
    rm -rf target/creusot
    cargo creusot --erasure-check

# Everything. 64-bit runs last, so why3find.proofs keeps its records.
verify: build test prove-32 prove-64