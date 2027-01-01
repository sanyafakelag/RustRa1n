import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Material.impl
import QtQuick.Layouts
import org.rustra1n.ui 1.0

AbstractButton {
    id: button
    property string iconName: ""
    property string variant: "secondary"
    property bool compact: false
    property string hint: ""
    readonly property color fg: !enabled ? theme.textMuted : variant === "primary" ? theme.primaryForeground : variant === "danger" ? theme.danger : variant === "ghost" ? theme.textSecondary : theme.accentText
    hoverEnabled: true
    Accessible.name: text || hint || iconName
    ToolTip.visible: hovered && !!hint
    ToolTip.text: hint
    ToolTip.delay: 450
    implicitHeight: compact ? 34 : 42
    implicitWidth: text.length ? row.implicitWidth + (compact ? 26 : 36) : implicitHeight
    opacity: enabled ? 1 : 0.65
    scale: pressed ? 0.975 : 1
    Behavior on scale {
        NumberAnimation {
            duration: 110
        }
    }

    background: Rectangle {
        color: !button.enabled ? theme.surfaceAlt : button.variant === "primary" ? theme.accent : button.variant === "danger" ? theme.dangerSoft : button.variant === "ghost" ? "transparent" : theme.accentSoft
        border.width: button.visualFocus ? 2 : 0
        border.color: button.fg
        radius: button.pressed ? 10 : height / 2
        Behavior on radius {
            NumberAnimation {
                duration: 160
                easing.type: Easing.OutCubic
            }
        }
        Behavior on color {
            ColorAnimation {
                duration: 170
            }
        }
        Ripple {
            anchors.fill: parent
            clip: true
            clipRadius: parent.radius
            anchor: button
            pressed: button.pressed
            active: button.hovered || button.down
            color: Qt.alpha(button.fg, 0.12)
        }
    }
    contentItem: Item {
        RowLayout {
            id: row
            anchors.centerIn: parent
            spacing: 7
            SvgIcon {
                visible: button.iconName.length > 0
                name: button.iconName
                size: button.compact ? 17 : 20
                color: button.fg
            }
            Text {
                visible: !!button.text
                textFormat: Text.PlainText
                text: button.text
                color: button.fg
                font.pixelSize: button.compact ? 13 : 14
                font.weight: Font.DemiBold
            }
        }
    }
}
