#!/bin/bash
# Locks the screen, and returns once it is locked: swayidle waits for that before the laptop sleeps.
# If our lock screen fails, swaylock takes its place.
set -uo pipefail

WAIT_STEPS=100 # of 0.05 seconds
BACKGROUND="${LOGIN_BACKGROUND:-/usr/local/bin/login-background}"

is_locked() { [[ "$(quickshell -c lock ipc call lock isLocked 2>/dev/null)" == true ]]; }

# Until the bootstrap has installed the lock screen
[[ -x $BACKGROUND ]] || exec swaylock -f

# One start at a time: the idle timer and the lid can ask for the lock together
exec 9>"$XDG_RUNTIME_DIR/lock-screen.lock"
flock 9

is_locked && exit 0
pgrep -xu "$USER" swaylock >/dev/null && exit 0

# The crash reporter would keep the connection of the crashed lock open, and the compositor would refuse swaylock
export QS_DISABLE_CRASH_HANDLER=1
# Only shell.qml ends with 42, after the right password. After any other end, the compositor keeps the screen locked
# and lets another program take over
# shellcheck disable=SC2016 # the inner shell reads its own status
setsid bash -c 'quickshell -c lock; [[ $? -eq 42 ]] || swaylock' >/dev/null 2>&1 9>&- &

for ((step = 0; step < WAIT_STEPS; step++)); do
    is_locked && exit 0
    sleep 0.05
done
echo 'The lock screen did not start: using swaylock.' >&2
pkill -xu "$USER" quickshell
exec swaylock -f 9>&-
