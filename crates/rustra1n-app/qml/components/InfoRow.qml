import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import org.rustra1n.ui 1.0

Item {
    id: root
    property string label: ""
    property string value: "Unavailable"
    property bool monospace: false
    property bool copyable: false
    property bool muted: value === "Unavailable" || value.length === 0

    implicitHeight: Math.max(34, content.implicitHeight + 10)
    Layout.fillWidth: true

    RowLayout {
        id: content
        anchors.fill: parent
        spacing: 12

        Text {
            text: root.label
            color: theme.textMuted
            font.pixelSize: 14
            Layout.preferredWidth: Math.min(root.width * 0.32, 142)
            elide: Text.ElideRight
        }

        Text {
            text: root.value.length > 0 ? root.value : "Unavailable"
            color: root.muted ? theme.textMuted : theme.textPrimary
            font.pixelSize: 14
            font.family: root.monospace && !root.muted ? theme.fontMono : theme.fontSans
            font.weight: root.muted ? Font.Normal : Font.Medium
            Layout.fillWidth: true
            wrapMode: Text.WrapAnywhere
            textFormat: Text.PlainText
        }

        AbstractButton {
            id: copyAction
            hoverEnabled: true
            focusPolicy: Qt.StrongFocus
            Accessible.name: "Copy " + root.label
            visible: root.copyable && !root.muted
            implicitWidth: 30
            implicitHeight: 28
            background: Rectangle {
                radius: theme.radiusSm
                color: copyAction.hovered ? theme.surfaceHover : "transparent"
                border.color: copyAction.visualFocus ? theme.accent : "transparent"
                border.width: 2
            }

            SvgIcon {
                anchors.centerIn: parent
                name: copiedTimer.running ? "check" : "copy"
                size: 16
                color: copiedTimer.running ? theme.success : theme.textSecondary
            }

            onClicked: {
                appWindow.copyText(root.value)
                copiedTimer.restart()
            }

            Timer {
                id: copiedTimer
                interval: 1200
            }
        }
    }

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: 1
        color: theme.border
        opacity: 0.36
    }
}
