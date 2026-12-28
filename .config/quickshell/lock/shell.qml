import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland

// The real lock. Start it with lock-screen.sh.
ShellRoot {
    // Files that change while the screen is locked, during "yadm pull" for example, must not touch the lock
    settings.watchFiles: false

    Password {
        id: sessionPassword
        onUnlocked: {
            // In this order: without the unlock, the compositor keeps the screen locked after the exit
            lock.locked = false;
            // Tells lock-screen.sh that this is the only good end
            Qt.exit(42);
        }
    }

    WlSessionLock {
        id: lock
        locked: true

        WlSessionLockSurface {
            id: surface
            color: Colours.water

            LockScreen {
                anchors.fill: parent
                // Another name than the property: with the same one, QML would connect the property to itself here
                password: sessionPassword
                screenName: surface.screen?.name ?? "unknown"
            }
        }
    }

    IpcHandler {
        target: "lock"

        // True once the compositor hides everything else
        function isLocked(): bool {
            return lock.secure;
        }
    }
}
