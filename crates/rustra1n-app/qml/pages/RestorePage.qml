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
                    text: "Restore"
                    color: theme.textPrimary
                    font.pixelSize: 30
                    font.weight: Font.DemiBold
                }
                Text {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: "Check your target and ticket before opening a restore session."
                    color: theme.textSecondary
                    font.pixelSize: 14
                }
            }
            Item { Layout.fillWidth: true }
            AppButton {
                text: "DFU guide"
                iconName: "info"
                compact: true
                enabled: !controller.operation_critical
                onClicked: root.openDfuGuide()
            }
        }

        // SHSH Restore
        SectionCard {
            Layout.fillWidth: true
            title: "Restore with SHSH2 Blobs"
            subtitle: "The target IPSW is shared by all restore options. A matching ticket is required for a blob restore."

            FileDropZone {
                title: "Target IPSW"
                filePath: controller.target_ipsw_path
                metaText: controller.target_ipsw_meta
                statusText: controller.target_ipsw_valid ? (controller.target_ipsw_version + " (" + controller.target_ipsw_build + ")") : ""
                statusTone: controller.target_ipsw_valid ? "success" : "neutral"
                onFileSelected: (p) => controller.select_target_ipsw(p)
                onCleared: controller.clear_target_ipsw()
            }

            FileDropZone {
                title: "SHSH2 Blob File"
                placeholder: "Drop an .shsh2 or .shsh file here or click Browse"
                nameFilters: ["SHSH blob (*.shsh2 *.shsh)", "All files (*)"]
                filePath: controller.shsh_path
                statusText: controller.shsh_path.length > 0 ? "Selected" : ""
                statusTone: "accent"
                onFileSelected: (p) => controller.select_shsh_file(p)
                onCleared: controller.clear_shsh_file()
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 8
                StatusBadge {
                    text: controller.restore_compat_level.toUpperCase()
                    tone: {
                        if (controller.restore_compat_level === "compatible") return "success"
                        if (controller.restore_compat_level === "warning") return "warning"
                        if (controller.restore_compat_level === "incompatible") return "danger"
                        return "neutral"
                    }
                    showDot: true
                }
                Text {
                    text: controller.restore_compat_summary
                    color: theme.textSecondary
                    font.pixelSize: 14
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                }
            }

            RowLayout {
                Layout.fillWidth: true
                Item { Layout.fillWidth: true }
                AppButton {
                    text: "Review SHSH restore"
                    hint: "Review the target IPSW and ticket before confirming data loss."
                    iconName: "restore"
                    variant: "danger"
                    enabled: appWindow.allowed("restore_blobs")
                    onClicked: root.requestConfirm(
                        "restore_blobs",
                        "Confirm Restore with SHSH Blobs",
                        "Restoring firmware will ERASE ALL DATA on the connected device and flash signed/SEP components via futurerestore.\n\nEnsure your SHSH2 blob and IPSW match your device. Continue?"
                    )
                }
            }
        }

        // A7 10.3.3 OTA
        SectionCard {
            Layout.fillWidth: true
            title: "Restore A7 to iOS 10.3.3 (Untethered OTA)"
            subtitle: "Available on iPhone 5s (iPhone6,1 / iPhone6,2), iPad Air (iPad4,1–4,3), and iPad mini 2 (iPad4,4 / iPad4,5). Requires exact build 14G60."

            RowLayout {
                Layout.fillWidth: true
                Text { text: appWindow.reason("restore_a7_1033"); color: theme.textSecondary; Layout.fillWidth: true; wrapMode: Text.Wrap }
                AppButton {
                    text: "Review A7 restore"
                    hint: "Check the iOS 10.3.3 OTA restore and erase warning."
                    iconName: "restore"
                    enabled: appWindow.allowed("restore_a7_1033")
                    onClicked: root.requestConfirm(
                        "restore_a7_1033",
                        "Confirm iOS 10.3.3 OTA Restore",
                        "This will ERASE the connected A7 device and restore iOS 10.3.3 (14G60) using OTA SEP and latest baseband. Continue?"
                    )
                }
            }
        }

        // Special Device Flows
        SectionCard {
            Layout.fillWidth: true
            title: "Additional device options"
            subtitle: "Note: Both iPad mini 4 iPadOS 16/17 and iPod touch 6 iOS 13/14 upgrades require macOS in upstream surrealra1n.sh."

            RowLayout {
                Layout.fillWidth: true
                spacing: 10
                AppButton {
                    text: controller.backend_supports_mini4_17 ? "iPad mini 4: iPadOS 16 / 17" : "iPad mini 4: iPadOS 16"
                    iconName: "info"
                    enabled: appWindow.allowed("mini4_special")
                    onClicked: root.requestConfirm(
                        "mini4_special",
                        "Experimental iPad mini 4 Upgrade",
                        "This is a macOS-only experimental tethered upgrade for iPad mini 4 (Wi-Fi, iPad5,1) with broken hardware features. Launch anyway?"
                    )
                }
                AppButton {
                    text: "iPod touch 6: iOS 13 / 14"
                    iconName: "info"
                    enabled: appWindow.allowed("touch6_special")
                    onClicked: root.requestConfirm(
                        "touch6_special",
                        "iPod touch 6 Tethered Upgrade",
                        "This is a macOS-only tethered upgrade for iPod touch 6 (iPod7,1). Installing iOS 13 wipes the device. Launch anyway?"
                    )
                }
            }
        }
    }
}
