#!/bin/bash
# Installs the login screen settings and makes greetd the login program from the next boot.
set -euo pipefail

rootfs="$HOME/.config/yadm/rootfs"
wallpaper="$HOME/.local/share/backgrounds/wallhaven-3qgj2d.png"
greeter_state="/var/lib/noctalia-greeter"

for file in etc/greetd/config.toml etc/pam.d/greetd usr/local/share/wayland-sessions/niri.desktop; do
    sudo install -D -m 644 "$rootfs/$file" "/$file"
done

# The login screen opens on the password of the user who runs this script
sed "s/LOGIN_USER/$USER/" "$rootfs$greeter_state/greeter.toml" |
    sudo install -o greeter -g greeter -m 644 /dev/stdin "$greeter_state/greeter.toml"
# Copied because the login screen runs as another user, who may not read this home folder
if [[ -f $wallpaper ]]; then
    sudo install -o greeter -g greeter -m 644 "$wallpaper" "$greeter_state/wallpaper.png"
fi

# --force takes over from another login program, such as GDM
sudo systemctl enable --force greetd
