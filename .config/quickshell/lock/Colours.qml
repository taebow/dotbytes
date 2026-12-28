pragma Singleton
import QtQuick
import Quickshell

// Neon HUD palette of the swaylock settings, kitty and Zed. The colours of the ring are softer, because it is large.
Singleton {
    readonly property color water: "#1c1a2c"
    readonly property color disc: "#1c1a2c"
    readonly property color text: "#c9d1e0"
    readonly property color ring: "#383552"
    readonly property color letter: "#7f75b8"
    readonly property color deleted: "#a8606f"
    readonly property color checking: "#4f8794"
    readonly property color wrong: "#a8606f"
    readonly property color cleared: "#a08a58"
    readonly property color capsLock: "#a08a58"
}
