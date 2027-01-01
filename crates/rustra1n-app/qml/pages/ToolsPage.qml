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

    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }

    readonly property var usbItems: {
        try { return JSON.parse(controller.usb_diagnostics_json) } catch (e) { return [] }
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
                    text: "USB diagnostics"
                    color: theme.textPrimary
                    font.pixelSize: 30
                    font.weight: Font.DemiBold
                }
                Text {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: "Check the USB connection, service access and backend utilities."
                    color: theme.textSecondary
                    font.pixelSize: 14
                }
            }
            Item { Layout.fillWidth: true }
            AppButton {
                text: "Refresh USB checks"
                hint: "Check device access, usbmuxd and installed USB tools."
                enabled: !controller.operation_critical
                iconName: "refresh"
                compact: true
                onClicked: controller.refresh_diagnostics()
            }
        }

        // USB Diagnostics
        SectionCard {
            Layout.fillWidth: true
            title: "Connection"
            subtitle: "Checks usbmuxd status, Apple USB enumeration via libusb-1.0, and irecovery availability."

            Repeater {
                model: root.usbItems
                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: diagRow.implicitHeight + 16
                    radius: theme.radiusMd
                    color: theme.surfaceAlt

                    RowLayout {
                        id: diagRow
                        anchors.fill: parent
                        anchors.margins: 8
                        spacing: 10
                        SvgIcon { name: "usb"; size: 15; color: modelData.ok ? theme.success : theme.warning }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2
                            Text {
                                text: modelData.label
                                color: theme.textPrimary
                                font.pixelSize: 14
                                font.weight: Font.Medium
                            }
                            Text {
                                text: modelData.detail
                                textFormat: Text.PlainText
                                color: theme.textMuted
                                font.pixelSize: 13
                                wrapMode: Text.WordWrap
                                Layout.fillWidth: true
                            }
                        }
                        StatusBadge {
                            text: modelData.status
                            tone: modelData.ok ? "success" : "warning"
                        }
                    }
                }
            }
        }

        // Backend Misc Utilities
        SectionCard {
            Layout.fillWidth: true
            title: "Backend maintenance"
            subtitle: !appWindow.allowed("clear_files") ? appWindow.reason("clear_files")
                : "Review the selected action before continuing. Clearing files removes locally prepared boot and restore data."

            Flow {
                Layout.fillWidth: true
                spacing: 10

                AppButton {
                    text: "Clear boot and restore files"
                    hint: "Review the folders that the backend can delete."
                    iconName: "trash"
                    variant: "danger"
                    enabled: appWindow.allowed("clear_files")
                    onClicked: root.requestConfirm(
                        "clear_files",
                        "Clear Boot & Restore Files",
                        "This invokes surrealra1n's cleanup option to delete `boot/`, `restorefiles/`, and `noseprestore/`.\n\nYou will need to recreate boot files before running Just Boot again. Continue?"
                    )
                }

                AppButton {
                    text: "Restore backend backup"
                    hint: "Requires a previous installation in surrealra1n.old."
                    iconName: "restore"
                    enabled: appWindow.allowed("rollback_backend")
                    onClicked: root.requestConfirm(
                        "rollback_backend",
                        "Rollback surrealra1n",
                        "Restore surrealra1n from `surrealra1n.old` backup?"
                    )
                }

                AppButton {
                    text: "Reinstall surrealra1n"
                    iconName: "refresh"
                    variant: "danger"
                    enabled: appWindow.allowed("reinstall_backend")
                    onClicked: root.requestConfirm(
                        "reinstall_backend",
                        "Reinstall surrealra1n",
                        "WARNING: Upstream reinstall wipes the entire surrealra1n folder and clones the development branch fresh. Continue?"
                    )
                }
            }
        }
    }
}
