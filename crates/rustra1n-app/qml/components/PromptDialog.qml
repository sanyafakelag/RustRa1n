import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import org.rustra1n.ui 1.0

Rectangle {
    id: root
    property bool active: false
    // "password" | "yesno" | "enter" | "anykey" | "menu" | "explicit_yes" | "filepath" | "text"
    property string kind: ""
    property string message: ""
    property string optionsJson: "[]"
    property bool isSensitive: false
    signal respond(string value, bool sensitive)

    onActiveChanged: inputField.clear()
    visible: active
    Layout.fillWidth: true
    implicitHeight: innerCol.implicitHeight + 24
    color: theme.accentSoft
    border.color: Qt.rgba(theme.accent.r, theme.accent.g, theme.accent.b, 0.45)
    border.width: 1
    radius: theme.radiusLg

    readonly property var parsedOptions: {
        try { return JSON.parse(optionsJson) } catch (e) { return [] }
    }

    ColumnLayout {
        id: innerCol
        anchors.fill: parent
        anchors.margins: 12
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            SvgIcon { name: root.isSensitive ? "lock" : "info"; size: 16; color: theme.accent }
            Text {
                text: root.isSensitive ? "Authentication Required" : "Backend Input Required"
                color: theme.textPrimary
                font.pixelSize: 14
                font.weight: Font.DemiBold
            }
            Item { Layout.fillWidth: true }
        }

        Text {
            text: root.message
            textFormat: Text.PlainText
            color: theme.textSecondary
            font.pixelSize: 14
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }

        // Yes / No
        RowLayout {
            visible: root.kind === "yesno"
            spacing: 8
            AppButton { text: "Yes"; variant: "primary"; compact: true; onClicked: root.respond("y", false) }
            AppButton { text: "No"; compact: true; onClicked: root.respond("n", false) }
        }

        // Enter / Any key
        RowLayout {
            visible: root.kind === "enter" || root.kind === "anykey"
            spacing: 8
            AppButton { text: "Continue"; variant: "primary"; compact: true; onClicked: root.respond("", false) }
        }

        // Menu buttons
        Flow {
            visible: root.kind === "menu"
            Layout.fillWidth: true
            spacing: 6

            Repeater {
                model: root.parsedOptions
                AppButton {
                    text: modelData.replace(/^\d+\.\s*/, "")
                    compact: true
                    onClicked: {
                        var idx = modelData.split(".")[0].trim()
                        root.respond(idx, false)
                    }
                }
            }
        }

        // Text / Password / FilePath / Explicit YES
        RowLayout {
            visible: (root.kind === "menu" && !root.parsedOptions.length) || root.kind === "password" || root.kind === "text" || root.kind === "filepath" || root.kind === "explicit_yes"
            Layout.fillWidth: true
            spacing: 8

            TextField {
                id: inputField
                Layout.fillWidth: true
                echoMode: root.isSensitive ? TextInput.Password : TextInput.Normal
                placeholderText: root.kind === "explicit_yes"
                    ? "Type YES to confirm..."
                    : (root.isSensitive ? "Password (redacted from logs)" : "Enter value...")
                color: theme.textPrimary
                placeholderTextColor: theme.textMuted
                font.family: theme.fontMono
                font.pixelSize: 14
                padding: 8
                background: Rectangle {
                    color: theme.surface
                    border.color: theme.borderStrong
                    border.width: 1
                    radius: theme.radiusMd
                }
                onAccepted: {
                    root.respond(text, root.isSensitive)
                    text = ""
                }
            }

            AppButton {
                text: root.isSensitive ? "Authenticate" : "Submit"
                variant: "primary"
                compact: true
                onClicked: {
                    root.respond(inputField.text, root.isSensitive)
                    inputField.text = ""
                }
            }
        }
    }
}
