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
        y: root.height < 550 ? 12 : 20
        spacing: root.height < 550 ? 10 : 16

        ColumnLayout {
            spacing: 2
            Text {
                text: "SSH Ramdisk"
                color: theme.textPrimary
                font.pixelSize: 30
                font.weight: Font.DemiBold
            }
            Text {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                text: "Check device compatibility and local files for surrealSSHRD."
                color: theme.textSecondary
                font.pixelSize: 14
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 10
            StatusBadge {
                text: Qt.platform.os === "osx" ? "macOS" : "macOS only"
                tone: Qt.platform.os === "osx" ? "accent" : "warning"
            }
            Text {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: theme.textSecondary
                font.pixelSize: 14
                text: Qt.platform.os === "osx" ? "Only select devices and backend versions are eligible."
                    : "You can inspect local files here. Starting an SSH ramdisk requires macOS and a compatible device."
            }
        }

        SectionCard {
            Layout.fillWidth: true
            title: "Session requirements"
            color: theme.surfaceAlt
            padding: root.height < 550 ? 12 : 18
            contentSpacing: 0
            InfoRow { label: "Device"; value: controller.device_connected ? controller.device_model_name : "Waiting for USB" }
            InfoRow { label: "Product type"; visible: controller.device_connected; value: controller.device_product_type; monospace: true }
            InfoRow { label: "Backend"; value: controller.backend_ready ? controller.backend_version : controller.backend_error || "Check the installation in Settings" }
            InfoRow { label: "Backend tools"; value: controller.backend_binaries_status }
            InfoRow { label: "Ramdisk files"; value: !controller.device_connected || controller.device_product_type === "Unavailable" ? "Waiting for device identification" : controller.sshrd_available ? "Found" : "Missing or incomplete in the backend folder" }
            InfoRow { label: "Version"; visible: controller.device_connected && controller.sshrd_available; value: controller.sshrd_version; monospace: true }
            InfoRow { label: "SSH endpoint"; value: "127.0.0.1:2222 (user: root)"; monospace: true }
        }

        RowLayout {
            Layout.fillWidth: true
            Text { text: appWindow.allowed("sshrd_a12") ? "Ready for review" : appWindow.reason("sshrd_a12"); color: theme.textSecondary; Layout.fillWidth: true; wrapMode: Text.WordWrap }
            AppButton {
                text: "Review ramdisk session"
                hint: "Review the device and ramdisk requirements."
                iconName: "sshrd"
                variant: "primary"
                enabled: controller.device_connected && Qt.platform.os === "osx" && appWindow.allowed("sshrd_a12")
                onClicked: root.startSshrd()
            }
        }
    }
}
