import QtQuick
import QtQuick.Layouts
import QtQuick.Dialogs
import org.rustra1n.ui 1.0

Rectangle {
    id: root
    property string title: "Select IPSW Firmware"
    property string placeholder: "Drop an .ipsw file here or click Browse"
    property string filePath: ""
    property string metaText: ""
    property string statusTone: "neutral"
    property string statusText: ""
    property var nameFilters: ["IPSW firmware (*.ipsw)", "All files (*)"]
    signal fileSelected(string path)
    signal cleared()

    Layout.fillWidth: true
    implicitHeight: Math.max(82, innerCol.implicitHeight + 24)
    radius: theme.radiusLg
    color: dropArea.containsDrag ? theme.accentSoft : theme.surfaceAlt
    border.width: dropArea.containsDrag || filePath.length > 0 ? 1 : 0
    border.color: dropArea.containsDrag ? theme.accent : (filePath.length > 0 ? theme.borderStrong : theme.border)

    Behavior on color { ColorAnimation { duration: theme.motion(100) } }
    Behavior on border.color { ColorAnimation { duration: theme.motion(100) } }

    DropArea {
        id: dropArea
        anchors.fill: parent
        keys: ["text/uri-list"]
        onDropped: (drop) => {
            if (drop.hasUrls && drop.urls.length > 0) {
                var raw = drop.urls[0].toString()
                root.fileSelected(raw)
                drop.acceptProposedAction()
            }
        }
    }

    FileDialog {
        id: fileDialog
        title: root.title
        nameFilters: root.nameFilters
        onAccepted: {
            root.fileSelected(selectedFile.toString())
        }
    }

    RowLayout {
        id: innerCol
        anchors.fill: parent
        anchors.margins: 12
        spacing: 12

        Rectangle {
            width: 36
            height: 36
            radius: theme.radiusMd
            color: theme.surface
            border.color: theme.border
            border.width: 1

            SvgIcon {
                anchors.centerIn: parent
                name: root.filePath.length > 0 ? "ipsw" : "upload"
                size: 18
                color: root.filePath.length > 0 ? theme.accent : theme.textMuted
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            RowLayout {
                Layout.fillWidth: true
                spacing: 8
                Text {
                    text: root.title
                    color: theme.textPrimary
                    font.pixelSize: 12
                    font.weight: Font.Medium
                }
                StatusBadge {
                    visible: root.statusText.length > 0
                    text: root.statusText
                    tone: root.statusTone
                }
            }

            Text {
                text: root.filePath.length > 0 ? root.filePath : root.placeholder
                color: root.filePath.length > 0 ? theme.textSecondary : theme.textMuted
                font.pixelSize: 12
                font.family: root.filePath.length > 0 ? theme.fontMono : theme.fontSans
                elide: Text.ElideMiddle
                Layout.fillWidth: true
            }

            Text {
                visible: root.metaText.length > 0
                text: root.metaText
                color: theme.textMuted
                font.pixelSize: 11
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
            }
        }

        RowLayout {
            spacing: 6
            AppButton {
                text: "Browse"
                iconName: "folder"
                compact: true
                onClicked: fileDialog.open()
            }
            AppButton {
                visible: root.filePath.length > 0
                iconName: "x"
                hint: "Clear selected file"
                variant: "ghost"
                compact: true
                onClicked: root.cleared()
            }
        }
    }
}
