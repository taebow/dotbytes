import QtQuick
import Quickshell
import Quickshell.Wayland

// Background of the login screen, behind tuigreet. install-login-screen.sh copies this file and the ones it needs.
ShellRoot {
    settings.watchFiles: false

    Variants {
        model: Quickshell.screens

        PanelWindow {
            id: background

            required property ShellScreen modelData

            screen: modelData
            color: Colours.water
            exclusionMode: ExclusionMode.Ignore
            WlrLayershell.layer: WlrLayer.Background
            anchors {
                top: true
                bottom: true
                left: true
                right: true
            }

            Swarm {
                anchors.fill: parent
                name: background.modelData.name
                keyLog: Quickshell.env("LOGIN_OUTPUT") ?? ""
            }
        }
    }
}
