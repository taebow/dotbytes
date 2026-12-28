import QtQuick
import Quickshell
import Quickshell.Services.Pam

// Password, its check and the state of the ring. Same rules and times as swaylock (password.c and render.c).
Scope {
    id: password

    enum Input { Idle, Cleared, Letter, Deleted, Other }
    enum Check { Idle, Running, Wrong }

    // Preview: accepts "test" and never asks the system
    property bool isPretend: false

    property int input: Password.Input.Idle
    property int check: Password.Check.Idle
    property bool isCapsLockOn: false
    property bool isUnlocked: false
    property int wrongCount: 0
    readonly property int longestPassword: 1000

    // Says that a key was pressed, never which one
    signal keyPressed(isDelete: bool)
    signal unlocked

    property string typed: ""
    property string sent: ""

    function press(event) {
        if (isUnlocked)
            return;
        const hasControl = event.modifiers & Qt.ControlModifier;
        followCapsLock(event);
        if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
            submit();
        } else if (event.key === Qt.Key_Escape || hasControl && [Qt.Key_U, Qt.Key_C, Qt.Key_Backspace, Qt.Key_Delete].includes(event.key)) {
            clear();
        } else if (hasControl && [Qt.Key_M, Qt.Key_D, Qt.Key_J].includes(event.key)) {
            submit();
        } else if (event.key === Qt.Key_Backspace || event.key === Qt.Key_Delete) {
            deleteLetter();
        } else if (event.text.length > 0 && event.text.charCodeAt(0) >= 32) {
            if (typed.length >= longestPassword)
                return;
            typed += event.text;
            show(Password.Input.Letter);
            keyPressed(false);
        } else {
            show(Password.Input.Other);
        }
    }

    function show(newInput) {
        input = newInput;
        inputTimer.restart();
        if (newInput === Password.Input.Cleared)
            forgetTimer.stop();
        else
            forgetTimer.restart();
    }

    function clear() {
        typed = "";
        show(Password.Input.Cleared);
    }

    function deleteLetter() {
        // By character: some take two places in a string
        typed = Array.from(typed).slice(0, -1).join("");
        if (typed.length === 0) {
            clear();
            return;
        }
        show(Password.Input.Deleted);
        keyPressed(true);
    }

    function submit() {
        // Without this, Enter alone would count as a wrong password
        if (typed.length === 0 || check === Password.Check.Running)
            return;
        input = Password.Input.Idle;
        check = Password.Check.Running;
        inputTimer.stop();
        forgetTimer.stop();
        wrongTimer.stop();
        sent = typed;
        typed = "";
        if (isPretend)
            pretendTimer.start();
        else if (!pam.start())
            finish(false);
    }

    function finish(isRight) {
        sent = "";
        if (isRight) {
            typed = "";
            check = Password.Check.Idle;
            input = Password.Input.Idle;
            isUnlocked = true;
            unlocked();
            return;
        }
        wrongCount++;
        check = Password.Check.Wrong;
        wrongTimer.restart();
    }

    // Qt does not give the state of Caps Lock: a letter shows it, and the key itself changes it
    function followCapsLock(event) {
        if (event.key === Qt.Key_CapsLock) {
            isCapsLockOn = !isCapsLockOn;
        } else if (event.text.toLowerCase() !== event.text.toUpperCase()) {
            const isUpperCase = event.text === event.text.toUpperCase();
            isCapsLockOn = isUpperCase !== Boolean(event.modifiers & Qt.ShiftModifier);
        }
    }

    Timer {
        id: inputTimer
        interval: 1500
        onTriggered: password.input = Password.Input.Idle
    }

    Timer {
        id: wrongTimer
        interval: 3000
        onTriggered: password.check = Password.Check.Idle
    }

    // Forgets a password that was started and left
    Timer {
        id: forgetTimer
        interval: 10000
        onTriggered: password.clear()
    }

    Timer {
        id: pretendTimer
        interval: 1200
        onTriggered: password.finish(password.sent === "test")
    }

    PamContext {
        id: pam
        config: "login"
        onPamMessage: {
            if (!responseRequired)
                return;
            // A second question means that the password was refused
            if (password.sent === "") {
                abort();
                password.finish(false);
                return;
            }
            respond(password.sent);
            password.sent = "";
        }
        onCompleted: result => password.finish(result === PamResult.Success)
    }
}
