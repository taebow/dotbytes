#!/bin/bash
# Builds the lock screen: the program that computes its background, and its shaders. Prints the path of the program.
set -euo pipefail
export PATH="$HOME/.local/bin:/usr/lib/qt6/bin:$PATH"

cd "$HOME/.config/quickshell/lock/shaders"
for shader in swarm ring; do
    qsb --glsl "300 es,330" -o "$shader.frag.qsb" "$shader.frag" >&2
done
build-login-background.sh
