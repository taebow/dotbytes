import QtQuick

// What one screen shows while it is locked: the swarm, and the ring in front of it.
Rectangle {
    id: lockScreen

    required property var password
    required property string screenName

    color: Colours.water
    focus: true
    Keys.onPressed: event => {
        password.press(event);
        event.accepted = true;
    }

    Swarm {
        id: swarm
        anchors.fill: parent
        name: lockScreen.screenName
    }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.BlankCursor
        onPositionChanged: mouse => swarm.moveMouse(mouse.x, mouse.y)
    }

    Ring {
        anchors.centerIn: parent
        // The ring is a bit less than half of the screen from side to side
        radius: Math.min(parent.width, parent.height) * 0.45 / 2
        password: lockScreen.password
    }

    Connections {
        target: lockScreen.password
        function onKeyPressed() {
            swarm.pressKey();
        }
    }
}
