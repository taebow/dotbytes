#!/bin/bash
# Installs the system files that only this laptop needs, from ~/.config/yadm/laptops/<hostname>.
# Files of the home folder need no script: yadm picks them by their ##hostname.<hostname> suffix.
set -euo pipefail

laptop_files="$HOME/.config/yadm/laptops/$(uname -n)"
[[ -d $laptop_files ]] || exit 0

mapfile -t files < <(cd "$laptop_files" && find . -type f -printf '%P\n')
for file in "${files[@]}"; do
    sudo install -D -m 644 "$laptop_files/$file" "/$file"
    echo "INSTALLED /$file"
done
