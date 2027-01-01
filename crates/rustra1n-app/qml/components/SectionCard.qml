import QtQuick
import QtQuick.Layouts
import org.rustra1n.ui 1.0

Rectangle {
    id: root
    property string title: ""
    property string subtitle: ""
    default property alias content: bodyLayout.data
    property int contentSpacing: 12
    property int padding: 8
    property bool headerBorder: false

    color: "transparent"
    border.color: theme.border
    border.width: 0
    radius: theme.radiusLg
    implicitHeight: outerLayout.implicitHeight + padding * 2

    ColumnLayout {
        id: outerLayout
        anchors.fill: parent
        anchors.margins: root.padding
        spacing: root.title.length > 0 ? 12 : 0

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 5
            visible: root.title.length > 0

            Text {
                textFormat: Text.PlainText
                text: root.title
                color: theme.textPrimary
                font.pixelSize: 19
                font.weight: Font.DemiBold
                Layout.fillWidth: true
            }

            Text {
                textFormat: Text.PlainText
                text: root.subtitle
                color: theme.textMuted
                font.pixelSize: 14
                wrapMode: Text.WordWrap
                visible: root.subtitle.length > 0
                Layout.fillWidth: true
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.topMargin: 8
                height: 1
                color: theme.border
                visible: root.headerBorder
            }
        }

        ColumnLayout {
            id: bodyLayout
            Layout.fillWidth: true
            spacing: root.contentSpacing
        }
    }
}
