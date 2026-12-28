#!/bin/bash
# Shows the login screen of the dotfiles in a window. Logins are pretended: do not type your password.
set -euo pipefail
export PATH="$HOME/.local/bin:$PATH"

preview="$XDG_RUNTIME_DIR/login-preview"
LOGIN_BACKGROUND="$(build-login-background.sh)"
export LOGIN_BACKGROUND

mkdir -p "$preview"
for file in niri.kdl kitty.conf tuigreet.toml; do
    sed -e "s|/etc/greetd|$preview|g" \
        -e "s|/usr/local/share/login-background|$HOME/.config/quickshell/lock|" \
        -e "s|/var/cache/tuigreet|$preview/cache|" \
        -e "s|tuigreet --config|tuigreet --mock --config|" \
        -e "s|LOGIN_USER|$USER|" \
        "$HOME/.config/yadm/rootfs/etc/greetd/$file" > "$preview/$file"
done
niri -c "$preview/niri.kdl"
