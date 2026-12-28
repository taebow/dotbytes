import QtQuick

// Ring in the middle of the screen. It says the same things as the ring of swaylock.
Item {
    id: ring

    required property var password
    readonly property bool isCleared: password.input === Password.Input.Cleared
    readonly property bool isChecking: password.check === Password.Check.Running
    readonly property bool isWrong: password.check === Password.Check.Wrong

    readonly property string message: {
        if (isCleared)
            return "Cleared";
        if (isChecking)
            return "Verifying";
        if (isWrong)
            return "Wrong";
        if (password.isCapsLockOn)
            return "Caps Lock";
        if (password.wrongCount > 0)
            return password.wrongCount > 999 ? "999+" : password.wrongCount;
        return "";
    }

    function pick(normal, cleared, checking, wrong, capsLock) {
        if (isCleared)
            return cleared;
        if (isChecking)
            return checking;
        if (isWrong)
            return wrong;
        return password.isCapsLockOn ? capsLock : normal;
    }

    // The light of the keys would mix with the colour of a message
    function darken() {
        effect.keyTimes = Qt.vector4d(-100, -100, -100, -100);
    }

    // Lights a new part of the ring, from a quarter to three quarters of a turn after the last one
    function light(isDelete) {
        const place = (effect.keyPlaces.x + 0.25 + Math.random() * 0.5) % 1;
        const now = clock.elapsedTime;
        effect.keyPlaces = Qt.vector4d(place, effect.keyPlaces.x, effect.keyPlaces.y, effect.keyPlaces.z);
        effect.keyDeletes = Qt.vector4d(isDelete ? 1 : 0, effect.keyDeletes.x, effect.keyDeletes.y, effect.keyDeletes.z);
        effect.keyTimes = Qt.vector4d(now, effect.keyTimes.x, effect.keyTimes.y, effect.keyTimes.z);
    }

    // Radius of the middle of the band
    property real radius: 90
    readonly property real thickness: radius * 0.05

    // Room for the scale around the band
    width: (radius * 1.08 + thickness) * 2
    height: width

    Connections {
        target: ring.password
        function onKeyPressed(isDelete) {
            ring.light(isDelete);
            bump.restart();
        }
        function onCheckChanged() {
            if (ring.isWrong)
                shake.restart();
            ring.darken();
        }
        function onInputChanged() {
            if (ring.isCleared)
                ring.darken();
        }
    }

    FrameAnimation {
        id: clock
        running: true
    }

    ShaderEffect {
        id: effect

        property vector4d keyTimes: Qt.vector4d(-100, -100, -100, -100)
        property real side: width
        property real radius: ring.radius
        property real thickness: ring.thickness
        property real seconds: clock.elapsedTime
        property color disc: Qt.alpha(Colours.disc, 0.45)
        property color ring: ring.pick(Colours.ring, Colours.cleared, Colours.checking, Colours.wrong, Colours.capsLock)
        property color letterColour: Colours.letter
        property color deleteColour: Colours.deleted
        property vector4d keyPlaces: Qt.vector4d(0, 0, 0, 0)
        property vector4d keyDeletes: Qt.vector4d(0, 0, 0, 0)
        property vector4d keyLights: Qt.vector4d(fade(keyTimes.x), fade(keyTimes.y), fade(keyTimes.z), fade(keyTimes.w))

        // From 1 to 0 in the 1.5 seconds during which swaylock shows a key
        function fade(time) {
            return Math.pow(Math.max(0, 1 - (seconds - time) / 1.5), 1.6);
        }

        anchors.fill: parent
        fragmentShader: "shaders/ring.frag.qsb"

        Behavior on ring {
            ColorAnimation { duration: 180 }
        }
    }

    Text {
        anchors.centerIn: parent
        text: ring.message
        color: ring.pick(Colours.text, Colours.cleared, Colours.checking, Colours.wrong, Colours.capsLock)
        font.family: "Adwaita Sans"
        font.pixelSize: ring.radius * 0.14
    }

    SequentialAnimation {
        id: bump
        NumberAnimation { target: ring; property: "scale"; to: 1.006; duration: 40 }
        NumberAnimation { target: ring; property: "scale"; to: 1; duration: 160; easing.type: Easing.OutQuad }
    }

    SequentialAnimation {
        id: shake
        NumberAnimation { target: ring; property: "anchors.horizontalCenterOffset"; to: -16; duration: 45 }
        NumberAnimation { target: ring; property: "anchors.horizontalCenterOffset"; to: 14; duration: 70 }
        NumberAnimation { target: ring; property: "anchors.horizontalCenterOffset"; to: -9; duration: 65 }
        NumberAnimation { target: ring; property: "anchors.horizontalCenterOffset"; to: 5; duration: 60 }
        NumberAnimation { target: ring; property: "anchors.horizontalCenterOffset"; to: 0; duration: 60 }
    }
}
