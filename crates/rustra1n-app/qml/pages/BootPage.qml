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
    readonly property bool compact: height < 590
    readonly property bool connected: controller.device_connected
    readonly property bool saved: controller.boot_ecid_hint !== "Unavailable"
    readonly property string deviceName: !connected ? "Connect your device"
        : controller.device_model_name !== "Unavailable" ? controller.device_model_name
        : controller.device_product_type !== "Unavailable" ? controller.device_product_type : "USB device detected"

    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }

    ColumnLayout {
        id: col
        width: Math.min(root.width - 56, 1060)
        x: (root.width - width) / 2
        y: root.compact ? 14 : 20
        spacing: root.compact ? 10 : 16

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
            AppButton {
                text: "DFU guide"
                iconName: "info"
                compact: true
                enabled: !controller.operation_critical
                onClicked: root.openDfuGuide()
            }
        }

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: details.implicitHeight + 2 * details.anchors.margins
            radius: theme.radiusLg
            color: theme.surfaceAlt
            RowLayout {
                id: details
                anchors.fill: parent
                anchors.margins: root.compact ? 14 : 20
                spacing: root.compact ? 16 : 24
                Item {
                    Layout.preferredHeight: root.connected ? (root.compact ? 174 : 208) : 126
                    Layout.preferredWidth: Math.min(196, col.width * 0.26)
                    DevicePortrait {
                        anchors.fill: parent
                        imageKey: root.connected ? controller.device_image_key : ""
                        showFallback: root.connected
                    }
                    SvgIcon {
                        anchors.centerIn: parent
                        name: "cable"
                        size: 62
                        color: theme.accent
                        visible: !root.connected
                    }
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    StatusBadge {
                        text: root.connected ? controller.device_mode : "Waiting for USB"
                        tone: !root.connected ? "neutral" : controller.device_mode === "Normal" ? "success" : "accent"
                        showDot: true
                    }
                    Text {
                        Layout.fillWidth: true
                        text: root.deviceName
                        textFormat: Text.PlainText
                        font.pixelSize: 24
                        font.weight: Font.DemiBold
                        wrapMode: Text.Wrap
                        color: theme.textPrimary
                    }
                    Text {
                        Layout.fillWidth: true
                        visible: !root.connected
                        text: "Connect with a USB data cable. Unlock the device and trust this computer if asked."
                        font.pixelSize: 15
                        wrapMode: Text.Wrap
                        color: theme.textSecondary
                    }
                    ColumnLayout {
                        visible: root.connected
                        Layout.fillWidth: true
                        spacing: 0
                        InfoRow { label: "Product type"; value: controller.device_product_type; monospace: true }
                        InfoRow { label: "ECID"; value: controller.device_ecid; monospace: true; copyable: true }
                        InfoRow { label: "Saved version"; value: root.saved ? controller.boot_ecid_hint : "No version linked to this ECID" }
                        InfoRow { label: "Boot files"; value: controller.boot_available_versions }
                    }
                }
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 10
            Text {
                text: "Installed firmware"
                font.pixelSize: 19
                font.weight: Font.DemiBold
                color: theme.textPrimary
            }
            ComboBox {
                id: versions
                objectName: "bootVersions"
                Accessible.name: "Installed firmware version"
                Layout.fillWidth: true
                implicitHeight: 50
                model: !root.connected || controller.boot_available_versions === "None" ? [] : controller.boot_available_versions.split(", ")
                enabled: !root.saved && count > 0 && !controller.operation_active
                currentIndex: root.saved ? model.indexOf(controller.boot_ecid_hint) : 0
                displayText: !root.connected ? "Waiting for device" : currentText ? "iOS  " + currentText : "No matching boot files"
                background: Rectangle {
                    radius: theme.radiusMd
                    color: versions.enabled ? theme.surface : theme.surfaceAlt
                    border.color: versions.activeFocus ? theme.accent : versions.hovered && versions.enabled ? theme.borderStrong : theme.border
                    border.width: versions.activeFocus ? 2 : 1
                }
                contentItem: Text {
                    leftPadding: 12
                    text: versions.displayText
                    font.pixelSize: 16
                    font.weight: Font.DemiBold
                    color: versions.currentText ? theme.textPrimary : theme.textMuted
                    verticalAlignment: Text.AlignVCenter
                }
                indicator: SvgIcon {
                    x: versions.width - 36
                    anchors.verticalCenter: parent.verticalCenter
                    size: 20
                    color: versions.enabled ? theme.accent : theme.textMuted
                    name: root.saved ? "lock" : "chevron_right"
                    rotation: root.saved ? 0 : 90
                }
            }
            Text {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: theme.textSecondary
                font.pixelSize: 14
                text: !root.connected ? "Available versions will appear here after the device is identified."
                    : !versions.currentText ? "Check that the boot files are complete for this model, then refresh USB."
                    : root.saved ? "This version is linked to the device’s ECID and cannot be changed here."
                    : "Files match the model only. Select the version prepared for this exact device."
            }
        }

        Text {
            visible: root.connected && /^(iPhone1[12]|iPad1[12]),/.test(controller.device_product_type)
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            color: theme.textSecondary
            text: "This model may require external Raspberry Pi Pico hardware. Review the backend requirements before starting."
        }

        RowLayout {
            Layout.fillWidth: true
            Text { text: root.connected ? appWindow.reason("tethered_boot") : "A USB connection is required to start."; color: theme.textSecondary; Layout.fillWidth: true; wrapMode: Text.WordWrap }
            AppButton {
                objectName: "reviewBoot"
                text: "Review boot"
                hint: "Check the device and iOS version before starting the session."
                iconName: "boot"
                variant: "primary"
                enabled: versions.currentText.length > 0 && appWindow.allowed("tethered_boot")
                onClicked: { controller.boot_choice = versions.currentText; root.startBoot() }
            }
        }
    }
}
