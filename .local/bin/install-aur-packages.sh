#!/bin/bash
# Installs yay if it is missing, then the missing packages of ~/.config/yadm/packages-aur.
set -euo pipefail

if ! command -v yay >/dev/null; then
    build_dir=$(mktemp -d)
    git clone https://aur.archlinux.org/yay.git "$build_dir"
    (cd "$build_dir" && makepkg -si)
    rm -rf "$build_dir"
fi

mapfile -t packages < <(grep -Ev '^(\[|#|$)' "$HOME/.config/yadm/packages-aur")
yay -S --needed "${packages[@]}"
