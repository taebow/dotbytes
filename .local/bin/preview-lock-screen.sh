#!/bin/bash
# Shows the lock screen in a window. It locks nothing, and its password is "test".
set -euo pipefail
export PATH="$HOME/.local/bin:$PATH"

LOGIN_BACKGROUND="$(build-login-background.sh)"
export LOGIN_BACKGROUND
quickshell -p "$HOME/.config/quickshell/lock/preview.qml"
