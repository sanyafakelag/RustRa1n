import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Switch {
    id: control
    property string hint: ""
    hoverEnabled: true
    focusPolicy: Qt.StrongFocus
    implicitWidth: 56
    implicitHeight: 40
    Layout.minimumHeight: implicitHeight
    Layout.maximumHeight: implicitHeight
    Layout.maximumWidth: implicitWidth
    Layout.minimumWidth: implicitWidth
    padding: 0
    Accessible.description: hint
    ToolTip.visible: (hovered || visualFocus) && hint.length > 0
    ToolTip.text: hint
    ToolTip.delay: 450
    contentItem: Item {}
    background: Rectangle {
        color: "transparent"
        radius: height / 2
        border.width: control.visualFocus ? 2 : 0
        border.color: theme.accent
    }
    indicator: Rectangle {
        id: track
        x: (control.width - width) / 2
        y: (control.height - height) / 2
        width: 48; height: 28; radius: 14
        color: !control.enabled ? (control.checked ? theme.borderStrong : theme.surfaceAlt)
            : control.checked ? theme.accent : theme.surfaceAlt
        border.width: 2
        border.color: !control.enabled ? theme.borderStrong : control.checked ? theme.accent : theme.textMuted
        Behavior on color { ColorAnimation { duration: theme.controlTime; easing.type: Easing.OutCubic } }
        Behavior on border.color { ColorAnimation { duration: theme.controlTime; easing.type: Easing.OutCubic } }
        Item {
            id: thumb
            width: 36; height: 36
            anchors.verticalCenter: parent.verticalCenter
            x: 14 + (track.width - 28) * control.visualPosition - width / 2
            Behavior on x { enabled: !control.pressed; NumberAnimation { duration: theme.controlTime; easing.type: Easing.OutCubic } }
            Rectangle {
                anchors.fill: parent; radius: 18
                color: Qt.alpha(theme.accent, !control.enabled ? 0 : control.pressed ? 0.18 : control.hovered ? 0.09 : 0)
                Behavior on color { ColorAnimation { duration: theme.controlTime; easing.type: Easing.OutCubic } }
            }
            Rectangle {
                anchors.centerIn: parent
                width: control.pressed ? 24 : control.checked ? 20 : 16
                height: width; radius: width / 2
                color: !control.enabled ? (control.checked ? theme.surface : theme.borderStrong)
                    : control.checked ? theme.primaryForeground : theme.textSecondary
                Behavior on width { NumberAnimation { duration: theme.controlTime; easing.type: Easing.OutCubic } }
                Behavior on color { ColorAnimation { duration: theme.controlTime; easing.type: Easing.OutCubic } }
            }
        }
    }
}
