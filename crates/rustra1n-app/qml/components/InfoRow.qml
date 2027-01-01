import QtQuick
import QtQuick.Layouts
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

        Rectangle {
            visible: root.copyable && !root.muted
            width: 24
            height: 22
            radius: theme.radiusSm
            color: copyArea.containsMouse ? theme.surfaceHover : "transparent"
            border.color: copyArea.containsMouse ? theme.border : "transparent"
            border.width: 1

            SvgIcon {
                anchors.centerIn: parent
                name: copiedTimer.running ? "check" : "copy"
                size: 13
                color: copiedTimer.running ? theme.success : theme.textSecondary
            }

            MouseArea {
                id: copyArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: {
                    appWindow.copyText(root.value)
                    copiedTimer.restart()
                }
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
        opacity: 0.55
    }
}
