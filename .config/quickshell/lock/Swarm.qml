import QtQuick
import Quickshell
import Quickshell.Io

// The swarm of login-background: that program computes it, the graphics card draws it.
Item {
    id: swarm

    required property string name
    readonly property string program: Quickshell.env("LOGIN_BACKGROUND") || "/usr/local/bin/login-background"
    // Same cells as on the login screen
    readonly property size cell: Qt.size(8, 16)
    readonly property size grid: Qt.size(Math.ceil(width / cell.width), Math.ceil(height / cell.height))
    property bool isWaiting: false
    property list<string> alphabet: []

    function pressKey() {
        background.write("key\n");
    }

    function moveMouse(x, y) {
        background.write(`mouse ${(x / cell.width).toFixed(2)} ${(y / cell.height).toFixed(2)}\n`);
    }

    function start() {
        if (background.running && grid.width > 0 && grid.height > 0)
            background.write(`size ${grid.width} ${grid.height}\n`);
    }

    onGridChanged: start()

    Process {
        id: background
        command: [swarm.program, "--pictures", `${Quickshell.env("XDG_RUNTIME_DIR")}/lock-pictures-${swarm.name}`]
        running: true
        stdinEnabled: true
        onStarted: swarm.start()
        stdout: SplitParser {
            onRead: line => {
                if (line.startsWith("alphabet ")) {
                    swarm.alphabet = Array.from(line.slice("alphabet ".length));
                    return;
                }
                cells.source = `file://${line}`;
                swarm.isWaiting = false;
            }
        }
    }

    // Stops by itself while the screen is off
    FrameAnimation {
        running: background.running
        onTriggered: {
            // Every second frame: 30 pictures per second
            if (swarm.isWaiting || currentFrame % 2 === 1)
                return;
            swarm.isWaiting = true;
            background.write("picture\n");
        }
    }

    Image {
        id: cells
        visible: false
        cache: false
        smooth: false
    }

    Row {
        id: letters
        Repeater {
            model: swarm.alphabet
            Text {
                required property string modelData
                // Room around each character: see swarm.frag
                width: swarm.cell.width * 3
                leftPadding: swarm.cell.width / 2
                height: swarm.cell.height
                text: modelData
                color: "white"
                font.family: "Hack Nerd Font"
                font.pixelSize: 13
                verticalAlignment: Text.AlignVCenter
            }
        }
    }

    ShaderEffectSource {
        id: alphabetPicture
        sourceItem: letters
        hideSource: true
        visible: false
        textureSize: Qt.size(letters.width * Screen.devicePixelRatio, letters.height * Screen.devicePixelRatio)
    }

    ShaderEffect {
        width: swarm.grid.width * swarm.cell.width
        height: swarm.grid.height * swarm.cell.height
        visible: cells.status === Image.Ready && swarm.alphabet.length > 0
        property var cells: cells
        property var alphabet: alphabetPicture
        property size grid: swarm.grid
        property real alphabetLength: swarm.alphabet.length
        property color water: Colours.water
        fragmentShader: "shaders/swarm.frag.qsb"
    }
}
