#!/bin/bash
# Installs the login screen settings and makes greetd the login program from the next boot.
set -euo pipefail
# The first login uses bash, which does not have this folder in its path
export PATH="$HOME/.local/bin:$PATH"

rootfs="$HOME/.config/yadm/rootfs"
wallpaper="$HOME/.local/share/backgrounds/wallhaven-3qgj2d.png"
greeter_state="/var/lib/noctalia-greeter"

files=(
    etc/greetd/config.toml
    etc/greetd/kitty.conf
    etc/greetd/niri.kdl
    etc/greetd/tuigreet.toml
    etc/pam.d/greetd
    usr/local/share/wayland-sessions/niri.desktop
)

# The lock screen uses it too. First, so that a failed build leaves the login screen as it is
background="$(build-login-background.sh)"
sudo install -D -m 755 "$background" /usr/local/bin/login-background
for file in login.qml Swarm.qml Colours.qml shaders/swarm.frag.qsb; do
    sudo install -D -m 644 "$HOME/.config/quickshell/lock/$file" "/usr/local/share/login-background/$file"
done

for file in "${files[@]}"; do
    sed "s/LOGIN_USER/$USER/" "$rootfs/$file" | sudo install -D -m 644 /dev/stdin "/$file"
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
