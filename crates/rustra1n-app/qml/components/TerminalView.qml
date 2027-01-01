import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import org.rustra1n.ui 1.0

Rectangle {
    id: root
    property string outputText: ""
    property bool inputEnabled: false
    property bool interactiveFallback: false
    property bool passwordMode: false
    signal sendCommand(string text)
    signal copyRequested(string value)
    signal saveRequested

    property string transcript: ""
    Timer {
        interval: 500; repeat: true; triggeredOnStart: true
        running: root.visible && sourceFilter.currentIndex === 4
        onTriggered: root.transcript = controller.transcript()
    }
    readonly property string shown: {
        const input = sourceFilter.currentIndex === 4 ? transcript : sourceFilter.currentIndex === 0 ? outputText : controller.log_text;
        const query = search.text.trim().toLowerCase();
        if (!query && sourceFilter.currentIndex <= 1)
            return input;
        return input.split("\n").filter(function (line) {
            return line.toLowerCase().includes(query) && (sourceFilter.currentIndex === 4 || sourceFilter.currentIndex < 2 || (sourceFilter.currentIndex === 2 ? /\[(WARN|ERROR)\]/.test(line) : /\[BACKEND\]/.test(line)));
        }).join("\n");
    }
    function followTail() {
        if (follow.checked)
            flick.contentY = Math.max(0, flick.contentHeight - flick.height);
    }
    Shortcut {
        sequences: [StandardKey.Find]
        enabled: root.visible
        onActivated: {
            search.forceActiveFocus();
            search.selectAll();
        }
    }
    color: theme.terminalBg
    radius: theme.radiusLg

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: 54
            color: theme.surfaceAlt
            radius: theme.radiusLg
            RowLayout {
                anchors.fill: parent
                anchors.margins: 9
                spacing: 8
                ComboBox {
                    id: sourceFilter
                    objectName: "logFilter"
                    model: ["Live output", "Session log", "Warnings & errors", "Backend", "Full PTY"]
                    Layout.preferredWidth: root.width > 740 ? 178 : 130
                    font.pixelSize: 13
                }
                TextField {
                    id: search
                    objectName: "searchLog"
                    Layout.fillWidth: true
                    placeholderText: "Search  ·  Ctrl+F"
                    selectByMouse: true
                    leftPadding: 34
                    rightPadding: 32
                    font.pixelSize: 14
                    background: Rectangle {
                        radius: theme.radiusMd
                        color: theme.surface
                        border.color: search.activeFocus ? theme.accent : theme.border
                        SvgIcon {
                            anchors.left: parent.left
                            anchors.leftMargin: 9
                            anchors.verticalCenter: parent.verticalCenter
                            name: "search"
                            size: 18
                        }
                    }
                    AppButton {
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        visible: search.text.length > 0
                        iconName: "x"
                        variant: "ghost"
                        compact: true
                        hint: "Clear search"
                        onClicked: search.clear()
                    }
                }
                Text {
                    visible: root.width > 730
                    text: "Follow"
                    color: theme.textSecondary
                    font.pixelSize: 14
                }
                AppSwitch {
                    id: follow
                    objectName: "followLog"
                    Accessible.name: "Follow new messages"
                    hint: "Scroll automatically as new log messages arrive."
                    checked: true
                    onToggled: root.followTail()
                }
                AppButton {
                    iconName: "copy"
                    compact: true
                    variant: "ghost"
                    hint: "Copy visible messages"
                    enabled: !!root.shown
                    onClicked: root.copyRequested(root.shown)
                }
                AppButton {
                    text: root.width > 730 ? "Export" : ""
                    iconName: "save"
                    compact: true
                    variant: "ghost"
                    hint: "Export complete session log"
                    onClicked: root.saveRequested()
                }
            }
        }

        // Scrollable console output
        Flickable {
            id: flick
            objectName: "logViewport"
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            contentWidth: width
            onContentHeightChanged: Qt.callLater(root.followTail)
            onHeightChanged: Qt.callLater(root.followTail)
            onMovementStarted: follow.checked = false
            boundsBehavior: Flickable.StopAtBounds
            contentHeight: termText.implicitHeight + 20

            TextEdit {
                id: termText
                objectName: "consoleText"
                width: flick.width - 24
                x: 12
                y: 10
                readOnly: true
                selectByMouse: true
                wrapMode: TextEdit.WrapAtWordBoundaryOrAnywhere
                color: theme.terminalText
                font.family: theme.fontMono
                font.pixelSize: 14
                textFormat: TextEdit.PlainText
                text: root.shown || (search.text || sourceFilter.currentIndex > 0 ? "No matching messages." : "Backend output will appear here.")
            }

            ScrollBar.vertical: ScrollBar {
                policy: ScrollBar.AsNeeded
            }
        }

        // Interactive input bar
        Rectangle {
            Layout.fillWidth: true
            height: 50
            color: theme.surface
            radius: theme.radiusLg

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                height: 8
                color: parent.color
            }

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                height: 1
                color: theme.border
            }

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 12
                anchors.rightMargin: 8
                spacing: 8

                Text {
                    text: root.interactiveFallback ? "Manual input  ›" : "›"
                    color: root.inputEnabled ? theme.accent : theme.textMuted
                    font.family: theme.fontMono
                    font.pixelSize: 14
                    font.weight: Font.DemiBold
                }

                TextField {
                    id: cmdInput
                    onEnabledChanged: if (!enabled)
                        clear()
                    maximumLength: 4095
                    Layout.fillWidth: true
                    enabled: root.inputEnabled
                    echoMode: root.passwordMode ? TextInput.Password : TextInput.Normal
                    placeholderText: root.inputEnabled ? (root.passwordMode ? "Enter password (not logged)..." : "Send input to running surrealra1n PTY...") : "Start a backend session to send interactive input"
                    color: theme.textPrimary
                    placeholderTextColor: theme.textMuted
                    font.family: theme.fontMono
                    font.pixelSize: 14
                    background: Item {}
                    onAccepted: {
                        if (root.inputEnabled) {
                            root.sendCommand(text);
                            text = "";
                        }
                    }
                }

                AppButton {
                    text: "Send"
                    iconName: "send"
                    compact: true
                    enabled: root.inputEnabled
                    onClicked: {
                        root.sendCommand(cmdInput.text);
                        cmdInput.text = "";
                    }
                }
            }
        }
    }
}
