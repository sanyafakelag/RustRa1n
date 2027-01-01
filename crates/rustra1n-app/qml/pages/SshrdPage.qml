import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import org.rustra1n.ui 1.0

Flickable {
    id: root
    contentWidth: width
    contentHeight: col.implicitHeight + 40
    clip: true
    signal startSshrd()

    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }

    ColumnLayout {
        id: col
        width: Math.min(root.width - 56, 1060)
        x: (root.width - width) / 2
        y: 20
        spacing: 16

        ColumnLayout {
            spacing: 2
            Text {
                text: "SSH Ramdisk (surrealSSHRD)"
                color: theme.textPrimary
                font.pixelSize: 30
                font.weight: Font.DemiBold
            }
            Text {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                text: "Check local ramdisk files for the connected device."
                color: theme.textSecondary
                font.pixelSize: 14
            }
        }

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: platWarn.implicitHeight + 24
            radius: theme.radiusLg
            color: theme.warningSoft
            border.color: Qt.rgba(theme.warning.r, theme.warning.g, theme.warning.b, 0.4)
            border.width: 1

            RowLayout {
                id: platWarn
                anchors.fill: parent
                anchors.margins: 12
                spacing: 10
                SvgIcon { name: "alert"; size: 18; color: theme.warning }
                Text {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    color: theme.warning
                    font.pixelSize: 14
                    text: "This operation is limited to select models on macOS. Check the installed backend before continuing."
                }
            }
        }

        SectionCard {
            Layout.fillWidth: true
            title: "Ramdisk Artifacts"
            headerBorder: true
            contentSpacing: 0

            InfoRow { label: "Device"; value: controller.device_connected ? controller.device_model_name : "Unavailable" }
            InfoRow { label: "ProductType"; value: controller.device_product_type; monospace: true }
            InfoRow { label: "SSHRD Available"; value: controller.sshrd_available ? "Yes" : "No" }
            InfoRow { label: "SSHRD Version"; value: controller.sshrd_version; monospace: true }
            InfoRow { label: "SSH Endpoint"; value: "127.0.0.1:2222 (user: root)"; monospace: true }
        }

        RowLayout {
            Layout.fillWidth: true
            Text { text: appWindow.reason("sshrd_a12"); color: theme.textSecondary; Layout.fillWidth: true; wrapMode: Text.WordWrap }
            AppButton {
                text: "Launch surrealSSHRD"
                iconName: "sshrd"
                variant: "primary"
                enabled: appWindow.allowed("sshrd_a12")
                onClicked: root.startSshrd()
            }
        }
    }
}
