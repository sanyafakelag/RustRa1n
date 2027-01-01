import QtQuick
import QtQuick.Layouts
import org.rustra1n.ui 1.0

Rectangle {
    id: root
    property string text: ""
    // "neutral" | "accent" | "success" | "warning" | "danger"
    property string tone: "neutral"
    property bool showDot: false

    readonly property color bgColor: {
        switch (tone) {
        case "accent": return theme.accentSoft
        case "success": return theme.successSoft
        case "warning": return theme.warningSoft
        case "danger": return theme.dangerSoft
        default: return theme.surfaceAlt
        }
    }

    readonly property color fgColor: {
        switch (tone) {
        case "accent": return theme.accentText
        case "success": return theme.success
        case "warning": return theme.warning
        case "danger": return theme.danger
        default: return theme.textSecondary
        }
    }

    readonly property color strokeColor: {
        switch (tone) {
        case "accent": return Qt.rgba(theme.accent.r, theme.accent.g, theme.accent.b, 0.35)
        case "success": return Qt.rgba(theme.success.r, theme.success.g, theme.success.b, 0.35)
        case "warning": return Qt.rgba(theme.warning.r, theme.warning.g, theme.warning.b, 0.35)
        case "danger": return Qt.rgba(theme.danger.r, theme.danger.g, theme.danger.b, 0.35)
        default: return theme.border
        }
    }

    color: bgColor
    border.color: strokeColor
    border.width: 0
    radius: 13
    implicitWidth: row.implicitWidth + 20
    implicitHeight: 26

    RowLayout {
        id: row
        anchors.centerIn: parent
        spacing: 6

        Rectangle {
            width: 6
            height: 6
            radius: 3
            color: root.fgColor
            visible: root.showDot
        }

        Text {
            text: root.text
            color: root.fgColor
            font.pixelSize: 12
            font.weight: Font.Medium
        }
    }
}
