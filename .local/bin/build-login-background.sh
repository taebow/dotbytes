#!/bin/bash
# Builds the animated background of the login screen, and prints the path of the program.
set -euo pipefail

export CARGO_TARGET_DIR="$HOME/.cache/login-background"
# rustup reads the Rust version from this folder
cd "$HOME/.config/yadm/login-background"
cargo build --release --locked >&2
echo "$CARGO_TARGET_DIR/release/login-background"
