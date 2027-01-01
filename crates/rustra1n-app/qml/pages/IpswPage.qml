import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import org.rustra1n.ui 1.0

Flickable {
    id: root
    contentWidth: width
    contentHeight: col.implicitHeight + 40
    clip: true

    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }

    readonly property var scannedItems: {
        try { return JSON.parse(controller.ipsw_library_json) } catch (e) { return [] }
    }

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
                    text: "IPSW Manager"
                    color: theme.textPrimary
                    font.pixelSize: 30
                    font.weight: Font.DemiBold
                }
                Text {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: "Inspect firmware metadata and compute file checksums locally."
                    color: theme.textSecondary
                    font.pixelSize: 14
                }
            }
            Item { Layout.fillWidth: true }
            AppButton {
                text: "Rescan folder"
                iconName: "refresh"
                compact: true
                onClicked: controller.scan_ipsw_folder()
            }
        }

        // Inspector Drop Zone
        SectionCard {
            Layout.fillWidth: true
            title: "Inspect IPSW archive"
            subtitle: "Reads BuildManifest.plist directly inside the ZIP without extracting the entire archive."

            FileDropZone {
                title: "Target IPSW file"
                filePath: controller.target_ipsw_path
                metaText: controller.target_ipsw_meta
                statusText: controller.target_ipsw_valid ? (controller.target_ipsw_version + " (" + controller.target_ipsw_build + ")") : (controller.target_ipsw_path.length > 0 ? "Invalid" : "")
                statusTone: controller.target_ipsw_valid ? "success" : "danger"
                onFileSelected: (p) => controller.select_target_ipsw(p)
                onCleared: controller.clear_target_ipsw()
            }

            RowLayout {
                Layout.fillWidth: true
                visible: controller.target_ipsw_path.length > 0
                spacing: 8
                AppButton {
                    text: controller.target_ipsw_hashes.startsWith("Computing") ? "Computing…" : "Compute checksums"
                    enabled: controller.target_ipsw_valid && !controller.target_ipsw_hashes.startsWith("Computing")
                    iconName: "shield"
                    compact: true
                    onClicked: controller.verify_target_ipsw_checksums()
                }
                Text {
                    text: controller.target_ipsw_hashes
                    color: theme.textMuted
                    font.family: theme.fontMono
                    font.pixelSize: 12
                    wrapMode: Text.WrapAnywhere
                    Layout.fillWidth: true
                }
            }
        }

        SectionCard {
            Layout.fillWidth: true
            title: "Signed builds"
            subtitle: "Check ipsw.me using the connected ProductType. Results expire after five minutes."
            RowLayout {
                Layout.fillWidth: true
                Text { Layout.fillWidth: true; wrapMode: Text.Wrap; text: controller.signing_text; textFormat: Text.PlainText; color: theme.textSecondary }
                AppButton {
                    text: controller.signing_text === "Checking…" ? "Checking…" : "Check signing"
                    iconName: "refresh"
                    enabled: controller.device_product_type !== "Unavailable" && controller.signing_text !== "Checking…"
                    onClicked: controller.query_signing()
                }
            }
        }

        // Directory Library
        SectionCard {
            Layout.fillWidth: true
            title: "Local IPSW folder"
            subtitle: controller.setting_ipsw_dir

            Text {
                visible: root.scannedItems.length === 0
                text: "No .ipsw files found in the configured directory."
                color: theme.textMuted
                font.pixelSize: 14
            }

            Repeater {
                model: root.scannedItems
                Rectangle {
                    Layout.fillWidth: true
                    height: 54
                    radius: theme.radiusMd
                    color: theme.surfaceAlt
                    border.color: theme.border
                    border.width: 1

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        spacing: 10

                        SvgIcon { name: "ipsw"; size: 16; color: modelData.valid ? theme.accent : theme.danger }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2
                            Text {
                                text: modelData.name
                                color: theme.textPrimary
                                font.pixelSize: 14
                                font.weight: Font.Medium
                                elide: Text.ElideMiddle
                                Layout.fillWidth: true
                            }
                            Text {
                                text: modelData.valid
                                    ? ("iOS " + modelData.version + " (" + modelData.build + ") · " + modelData.size_label + " · " + modelData.types)
                                    : modelData.error
                                color: theme.textMuted
                                font.pixelSize: 13
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                        }

                        AppButton {
                            text: "Base"
                            compact: true
                            enabled: modelData.valid
                            onClicked: controller.select_base_ipsw(modelData.path)
                        }
                        AppButton {
                            text: "Use as Target"
                            compact: true
                            enabled: modelData.valid
                            onClicked: controller.select_target_ipsw(modelData.path)
                        }
                    }
                }
            }
        }
    }
}
