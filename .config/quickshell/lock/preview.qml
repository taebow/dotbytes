import QtQuick
import Quickshell

// The lock screen in a window. It locks nothing, and its password is "test".
ShellRoot {
    Password {
        id: sessionPassword
        isPretend: true
        onUnlocked: Qt.quit()
    }

    FloatingWindow {
        title: "Lock screen preview"
        implicitWidth: 1280
        implicitHeight: 800
        onClosed: Qt.quit()

        LockScreen {
            anchors.fill: parent
            password: sessionPassword
            screenName: "preview"
        }
    }
}
