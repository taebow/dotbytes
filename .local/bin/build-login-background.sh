#!/bin/bash
# Builds the animated background of the login screen and of the lock screen: the program that computes it, and the
# shaders that draw it and the ring. Prints the path of the program.
set -euo pipefail
export PATH="$HOME/.local/bin:/usr/lib/qt6/bin:$PATH"

cd "$HOME/.config/quickshell/lock/shaders"
for shader in swarm ring; do
    qsb --glsl "300 es,330" -o "$shader.frag.qsb" "$shader.frag" >&2
done

export CARGO_TARGET_DIR="$HOME/.cache/login-background"
# rustup reads the Rust version from this folder
cd "$HOME/.config/yadm/login-background"
cargo build --release --locked >&2
echo "$CARGO_TARGET_DIR/release/login-background"
