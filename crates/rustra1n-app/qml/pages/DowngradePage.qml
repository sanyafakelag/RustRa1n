import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import org.rustra1n.ui 1.0

Flickable {
    id: root
    contentWidth: width
    contentHeight: col.implicitHeight + 40
    clip: true
    signal requestConfirm(string opKey, string title, string message)
    signal openDfuGuide()
    signal navigate(string pageId)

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
                    text: "Tethered Downgrade"
                    color: theme.textPrimary
                    font.pixelSize: 30
                    font.weight: Font.DemiBold
                }
                Text {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: "Install an earlier iOS version. Back up your data first. You will need this computer to start the device again."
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

        // Compatibility card
        SectionCard {
            Layout.fillWidth: true
            title: "1   Check compatibility"

            RowLayout {
                Layout.fillWidth: true
                spacing: 10
                StatusBadge {
                    text: controller.downgrade_compat_level.toUpperCase()
                    tone: {
                        if (controller.downgrade_compat_level === "compatible") return "success"
                        if (controller.downgrade_compat_level === "warning") return "warning"
                        if (controller.downgrade_compat_level === "incompatible") return "danger"
                        return "neutral"
                    }
                    showDot: true
                }
                Text {
                    text: controller.downgrade_compat_summary
                    color: theme.textPrimary
                    font.pixelSize: 14
                    font.weight: Font.Medium
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                }
            }

            Text {
                visible: controller.downgrade_compat_details.length > 0
                text: controller.downgrade_compat_details
                color: theme.textSecondary
                font.pixelSize: 14
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
            }
        }

        // 2   Choose firmware
        SectionCard {
            Layout.fillWidth: true
            title: "2   Choose firmware"
            subtitle: "Select both archives to check model and build information. Choose the same files at the backend prompts."

            FileDropZone {
                title: "Target IPSW"
                placeholder: "Drop target iOS version .ipsw here or click Browse"
                filePath: controller.target_ipsw_path
                metaText: controller.target_ipsw_meta
                statusText: controller.target_ipsw_valid ? (controller.target_ipsw_version + " (" + controller.target_ipsw_build + ")") : (controller.target_ipsw_path.length > 0 ? "Invalid" : "")
                statusTone: controller.target_ipsw_valid ? "success" : "danger"
                onFileSelected: (p) => controller.select_target_ipsw(p)
                onCleared: controller.clear_target_ipsw()
            }

            FileDropZone {
                title: "Base IPSW"
                placeholder: "Drop latest signed base .ipsw here or click Browse"
                filePath: controller.base_ipsw_path
                metaText: controller.base_ipsw_meta
                statusText: controller.base_ipsw_valid ? (controller.base_ipsw_version + " (" + controller.base_ipsw_build + ")") : (controller.base_ipsw_path.length > 0 ? "Invalid" : "")
                statusTone: controller.base_ipsw_valid ? "success" : "danger"
                onFileSelected: (p) => controller.select_base_ipsw(p)
                onCleared: controller.clear_base_ipsw()
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.leftMargin: 8
            Text { text: controller.signing_text; Layout.fillWidth: true; color: theme.textSecondary; wrapMode: Text.Wrap }
            AppButton {
                text: "Check signing"; iconName: "refresh"; compact: true
                hint: "Send ProductType to ipsw.me"
                enabled: controller.device_product_type !== "Unavailable" && controller.signing_text !== "Checking…"
                onClicked: controller.query_signing()
            }
        }

        // Backend Options (strictly real surrealra1n flags)
        SectionCard {
            Layout.fillWidth: true
            title: "3   Review options"
            subtitle: "Only flags verified in surrealra1n.sh are exposed."

            RowLayout {
                Layout.fillWidth: true
                ColumnLayout {
                    Layout.fillWidth: true
                    Text { text: "Legacy APFS handling"; color: theme.textPrimary; font.weight: Font.DemiBold; font.pixelSize: 16 }
                    Text { text: "Use the legacy APFS filesystem handler."; color: theme.textSecondary }
                }
                Switch {
                    id: legacy
                    objectName: "legacySwitch"
                    Accessible.name: "Legacy APFS handling"
                    checked: controller.setting_legacy_apfs
                    enabled: !controller.operation_active
                    onToggled: controller.set_legacy_apfs(checked)
                    indicator: Rectangle {
                        implicitWidth: 52; implicitHeight: 32; radius: 16
                        x: legacy.leftPadding; y: (legacy.height-height)/2
                        color: legacy.checked ? theme.accent : theme.surfaceAlt
                        border.color: legacy.activeFocus ? theme.textPrimary : legacy.checked ? theme.accent : theme.textMuted
                        border.width: 2
                        Behavior on color { ColorAnimation { duration: 160 } }
                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            x: legacy.checked ? 24 : 8
                            width: legacy.checked ? 24 : 16
                            height: width; radius: width/2
                            color: legacy.checked ? theme.primaryForeground : theme.textSecondary
                            Behavior on x { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
                            Behavior on width { NumberAnimation { duration: 160 } }
                        }
                    }
                }
            }

            Text {
                text: "Uses linux-apfs-rw instead of libdmg-apfs. This deprecated compatibility option should remain disabled unless required for troubleshooting."
                color: theme.textMuted
                font.pixelSize: 14
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
            }
        }

        // Action Bar
        RowLayout {
            Layout.fillWidth: true
            spacing: 10
            Text { Layout.fillWidth: true; wrapMode: Text.Wrap; color: theme.textSecondary; text: appWindow.reason("tethered_downgrade") }
            AppButton {
                text: "Open Console"
                iconName: "sshrd"
                onClicked: root.navigate("operation")
            }
            AppButton {
                text: "Review downgrade"
                iconName: "downgrade"
                variant: "primary"
                enabled: appWindow.allowed("tethered_downgrade")
                onClicked: {
                    root.requestConfirm(
                        "tethered_downgrade",
                        "Confirm Tethered Downgrade",
                        "Install iOS " + controller.target_ipsw_version + " on " + controller.device_model_name + "?\n\nThis operation may erase data on the connected device and requires entering DFU mode. Continue?"
                    )
                }
            }
        }
    }
}
