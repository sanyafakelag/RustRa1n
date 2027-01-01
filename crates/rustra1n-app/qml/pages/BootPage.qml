import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import org.rustra1n.ui 1.0

Flickable {
    id: root
    contentWidth: width
    contentHeight: col.implicitHeight + 40
    clip: true
    signal openDfuGuide()
    signal startBoot()

    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }

    ColumnLayout {
        id: col
        width: Math.min(root.width - 56, 1060)
        x: (root.width - width) / 2
        y: 20
        spacing: 16

        RowLayout {
            Layout.fillWidth: true
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 5
                Text {
                    text: "Tethered Boot"
                    color: theme.textPrimary
                    font.pixelSize: 30
                    font.weight: Font.DemiBold
                }
                Text {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: "Start a device that already has a tethered installation. Keep the USB cable connected."
                    color: theme.textSecondary
                    font.pixelSize: 14
                }
            }
            Item { Layout.fillWidth: true }
            AppButton {
                text: "DFU Guide"
                iconName: "info"
                compact: true
                onClicked: root.openDfuGuide()
            }
        }

        SectionCard {
            Layout.fillWidth: true
            title: "1   Check your device"
            headerBorder: true
            contentSpacing: 0

            InfoRow { label: "Device"; value: controller.device_connected ? controller.device_model_name : "Unavailable" }
            InfoRow { label: "ECID"; value: controller.device_ecid; monospace: true }
            InfoRow { label: "Saved version"; value: controller.boot_ecid_hint; monospace: true }
            InfoRow { label: "Complete file sets"; value: controller.boot_available_versions; monospace: true }
            InfoRow { label: "Current Mode"; value: controller.device_mode }
        }

        SectionCard {
            Layout.fillWidth: true
            title: "2   Choose the installed version"
            ComboBox {
                id: versions
                objectName: "bootVersions"
                Layout.fillWidth: true
                model: controller.boot_available_versions === "None" ? [] : controller.boot_available_versions.split(", ")
                enabled: controller.boot_ecid_hint === "Unavailable" && count > 0 && !controller.operation_active
                currentIndex: controller.boot_ecid_hint === "Unavailable" ? 0 : model.indexOf(controller.boot_ecid_hint)
                displayText: currentText ? "iOS  " + currentText : "No matching files"

            }
            Text {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: theme.textSecondary
                font.pixelSize: 14
                text: controller.boot_ecid_hint !== "Unavailable" ? "The backend uses the version saved for this ECID." : "Files match the model only. Choose the version prepared for this exact device."
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Text { text: appWindow.reason("tethered_boot"); color: theme.textSecondary; Layout.fillWidth: true; wrapMode: Text.WordWrap }
            AppButton {
                text: "3   Review boot"
                iconName: "boot"
                variant: "primary"
                enabled: versions.currentText.length > 0 && appWindow.allowed("tethered_boot")
                onClicked: { controller.boot_choice = versions.currentText; root.startBoot() }
            }
        }
    }
}
