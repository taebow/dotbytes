#!/bin/bash
# Installs the missing packages of ~/.config/yadm/packages; the ones already installed stay untouched.
mapfile -t packages < <(grep -Ev '^(\[|#|$)' "$HOME/.config/yadm/packages")
sudo pacman -S --needed "${packages[@]}"
