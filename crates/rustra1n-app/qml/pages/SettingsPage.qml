import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import QtQuick.Dialogs
import org.rustra1n.ui 1.0

Flickable {
    id: root
    objectName: "settingsPage"
    contentWidth: width
    contentHeight: col.implicitHeight + 40
    clip: true
    signal requestConfirm(string opKey, string title, string message)

    ScrollBar.vertical: ScrollBar {
        policy: ScrollBar.AsNeeded
    }

    readonly property var depItems: {
        try {
            return JSON.parse(controller.dependencies_json);
        } catch (e) {
            return [];
        }
    }

    FolderDialog {
        id: backendDirDialog
        title: "Select surrealra1n Repository Directory"
        onAccepted: backendPathField.text = decodeURIComponent(selectedFolder.toString().replace(/^file:\/\//, ""))
    }

    FolderDialog {
        id: ipswDirDialog
        title: "Select Default IPSW folder"
        onAccepted: controller.set_ipsw_dir(selectedFolder.toString())
    }

    FileDialog {
        id: exportLogsDialog
        title: "Export RustRa1n Logs"
        fileMode: FileDialog.SaveFile
        defaultSuffix: "log"
        nameFilters: ["Log files (*.log)", "Text files (*.txt)"]
        onAccepted: controller.export_logs(selectedFile.toString())
    }

    ColumnLayout {
        id: col
        width: Math.min(root.width - 56, 1060)
        x: (root.width - width) / 2
        y: 20
        spacing: 16

        ColumnLayout {
            spacing: 2
            Text {
                text: "Settings"
                color: theme.textPrimary
                font.pixelSize: 30
                font.weight: Font.DemiBold
            }
            Text {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: "Personalize RustRa1n and check your installation."
                color: theme.textSecondary
                font.pixelSize: 14
            }
        }

        // IPSW & Appearance
        SectionCard {
            Layout.fillWidth: true
            title: "Appearance and storage"

            RowLayout {
                Layout.fillWidth: true
                spacing: 8
                Text {
                    text: "IPSW folder"
                    color: theme.textSecondary
                    font.pixelSize: 14
                    Layout.preferredWidth: 120
                }
                TextField {
                    id: ipswDirField
                    Layout.fillWidth: true
                    text: controller.setting_ipsw_dir
                    color: theme.textPrimary
                    font.family: theme.fontMono
                    font.pixelSize: 14
                    padding: 8
                    background: Rectangle {
                        color: theme.surfaceAlt
                        border.color: theme.border
                        border.width: 1
                        radius: theme.radiusMd
                    }
                    onAccepted: controller.set_ipsw_dir(text)
                }
                AppButton {
                    text: "Browse"
                    iconName: "folder"
                    compact: true
                    onClicked: ipswDirDialog.open()
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 8
                Text {
                    text: "Dark theme"
                    color: theme.textSecondary
                    font.pixelSize: 14
                    Layout.preferredWidth: 120
                }
                AppSwitch {
                    objectName: "settingsTheme"
                    Accessible.name: "Dark theme"
                    hint: "Use the dark theme throughout RustRa1n."
                    checked: theme.dark
                    onToggled: controller.set_theme(checked ? "dark" : "light")
                }
                Text {
                    text: theme.dark ? "On" : "Off"
                    color: theme.textSecondary
                    font.pixelSize: 14
                }
                Item {
                    Layout.fillWidth: true
                }
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: 10
                Text {
                    text: "Accent color"
                    color: theme.textSecondary
                    Layout.preferredWidth: 120
                }
                Repeater {
                    model: Object.keys(theme.palettes)
                    AbstractButton {
                        id: swatch
                        required property string modelData
                        implicitHeight: 36
                        implicitWidth: 36
                        Accessible.name: modelData
                        hoverEnabled: true
                        ToolTip.text: modelData
                        ToolTip.visible: hovered
                        background: Rectangle {
                            color: theme.palettes[swatch.modelData][theme.dark ? 1 : 0]
                            radius: width / 2
                            border.width: swatch.visualFocus ? 2 : 0
                            border.color: theme.textPrimary
                            scale: swatch.hovered ? 1.1 : 1
                            Behavior on scale {
                                NumberAnimation {
                                    duration: theme.motion(130)
                                }
                            }
                        }
                        contentItem: Item {
                            SvgIcon {
                                visible: controller.setting_accent === swatch.modelData
                                anchors.centerIn: parent
                                name: "check"
                                size: 22
                                color: theme.primaryForeground
                            }
                        }
                        onClicked: controller.change_accent(modelData)
                    }
                }
                Item {
                    Layout.fillWidth: true
                }
            }
        }

        // Backend configuration
        SectionCard {
            Layout.fillWidth: true
            title: "surrealra1n backend"
            subtitle: "Choose a trusted installation. The USB watcher may run its bundled irecovery tool."
            headerBorder: true

            RowLayout {
                Layout.fillWidth: true
                spacing: 8
                TextField {
                    id: backendPathField
                    enabled: !controller.operation_active
                    Layout.fillWidth: true
                    text: controller.setting_backend_path
                    color: theme.textPrimary
                    font.family: theme.fontMono
                    font.pixelSize: 14
                    padding: 8
                    background: Rectangle {
                        color: theme.surfaceAlt
                        border.color: theme.border
                        border.width: 1
                        radius: theme.radiusMd
                    }
                    onAccepted: if (applyFolder.enabled) applyFolder.click()
                }
                AppButton {
                    text: "Browse"
                    iconName: "folder"
                    compact: true
                    enabled: !controller.operation_active
                    onClicked: backendDirDialog.open()
                }
                AppButton {
                    id: applyFolder
                    text: "Apply folder"
                    hint: "Validate the backend script and refresh USB and dependency checks."
                    enabled: !controller.operation_active && !!backendPathField.text.trim() && backendPathField.text !== controller.setting_backend_path
                    variant: "primary"
                    compact: true
                    onClicked: controller.set_backend_path(backendPathField.text)
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0
                InfoRow {
                    label: "Status"
                    value: controller.backend_ready ? "Ready" : (controller.backend_error.length > 0 ? controller.backend_error : "Not configured")
                }
                InfoRow {
                    label: "Backend Version"
                    value: controller.backend_version
                    monospace: true
                }
                InfoRow {
                    label: "Branch"
                    value: controller.backend_branch_label
                    monospace: true
                }
                InfoRow {
                    label: "Git Commit"
                    value: controller.backend_commit
                    monospace: true
                    copyable: true
                }
                InfoRow {
                    label: "Internal Binaries"
                    value: controller.backend_binaries_status
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 8
                AppButton {
                    text: "Switch to stable"
                    hint: "Use the main branch of surrealra1n."
                    compact: true
                    enabled: appWindow.allowed("switch_stable")
                    onClicked: root.requestConfirm("switch_stable", "Switch Backend to Stable", "The backend can replace local files with the stable branch. Save any local changes before continuing.")
                }
                AppButton {
                    text: "Switch to development"
                    hint: "Use the experimental branch of surrealra1n."
                    compact: true
                    enabled: appWindow.allowed("switch_dev")
                    onClicked: root.requestConfirm("switch_dev", "Switch Backend to Development", "The development branch contains experimental changes. Save local backend edits before switching.")
                }
                Item {
                    Layout.fillWidth: true
                }
                AppButton {
                    text: "Refresh"
                    iconName: "refresh"
                    variant: "ghost"
                    compact: true
                    enabled: !controller.operation_active
                    hint: "Read the installed backend version and branch again."
                    onClicked: controller.refresh_backend()
                }
            }
        }

        Text {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            color: theme.textSecondary
            text: controller.operation_active ? "Finish the current session to change the backend."
                : !appWindow.allowed("switch_stable") && !appWindow.allowed("switch_dev") ? appWindow.reason("switch_dev")
                : "Switching branches updates the backend installation. The current branch is shown above."
        }

        ConfirmDestructiveDialog {
            id: clearBuffer
            title: "Clear the session log?"
            message: "Remove the messages held in memory. Saved files and the full PTY transcript stay available."
            confirmLabel: "Clear log"
            onConfirmed: controller.clear_logs()
        }

        // Logs management
        SectionCard {
            Layout.fillWidth: true
            title: "Logging"
            subtitle: "Current session log: " + (controller.current_log_file.length > 0 ? controller.current_log_file : "In-memory only")

            RowLayout {
                Layout.fillWidth: true
                spacing: 8
                AppButton {
                    text: "Export logs"
                    enabled: !!controller.log_text
                    iconName: "save"
                    compact: true
                    onClicked: exportLogsDialog.open()
                }
                AppButton {
                    text: "Copy logs"
                    enabled: !!controller.log_text
                    iconName: "copy"
                    compact: true
                    onClicked: appWindow.copyText(controller.log_text)
                }
                AppButton {
                    text: "Clear session log"
                    hint: "Clear the in-memory log while keeping saved files."
                    enabled: !controller.operation_active && !!controller.log_text
                    iconName: "trash"
                    variant: "ghost"
                    compact: true
                    onClicked: clearBuffer.open()
                }
                Item {
                    Layout.fillWidth: true
                }
            }
        }

        // Dependency Checker
        SectionCard {
            Layout.fillWidth: true
            title: "System Dependencies"
            subtitle: "Tools are checked on PATH. Library checks use pkg-config and show build dependencies. Install hints are never executed here."

            RowLayout {
                Layout.fillWidth: true
                Item {
                    Layout.fillWidth: true
                }
                AppButton {
                    text: "Re-check Dependencies"
                    iconName: "refresh"
                    compact: true
                    onClicked: controller.refresh_dependencies()
                }
            }

            Repeater {
                model: root.depItems
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    Layout.minimumHeight: 28

                    StatusBadge {
                        text: modelData.installed ? "OK" : (modelData.required ? "MISSING" : "OPTIONAL")
                        tone: modelData.installed ? "success" : (modelData.required ? "danger" : "warning")
                        Layout.minimumWidth: implicitWidth
                    }
                    Text {
                        text: modelData.name
                        color: theme.textPrimary
                        font.family: theme.fontMono
                        font.pixelSize: 14
                        Layout.preferredWidth: Math.min(190, root.width * 0.24)
                        elide: Text.ElideRight
                    }
                    Text {
                        text: modelData.category + "   ·   " + (modelData.installed ? modelData.detail : modelData.hint)
                        wrapMode: Text.Wrap
                        color: theme.textMuted
                        font.pixelSize: 13
                        Layout.fillWidth: true
                    }
                }
            }
        }

        component CreditLine: Text {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            textFormat: Text.StyledText
            color: theme.textSecondary
            linkColor: theme.accentText
            font.pixelSize: 14
            lineHeight: 1.3
            onLinkActivated: link => Qt.openUrlExternally(link)
            HoverHandler { cursorShape: parent.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
        }

        SectionCard {
            Layout.fillWidth: true
            title: "About & Credits"
            RowLayout {
                spacing: 14
                Image {
                    Layout.preferredWidth: 56
                    Layout.preferredHeight: 56
                    source: "qrc:/assets/rustra1n.svg"
                    sourceSize: Qt.size(128, 128)
                    fillMode: Image.PreserveAspectFit
                    mipmap: true
                    Accessible.ignored: true
                }
                Text { text: "RustRa1n"; font.pixelSize: 24; font.weight: Font.DemiBold; color: theme.textPrimary }
                StatusBadge { text: Qt.application.version; tone: "accent" }
            }
            CreditLine {
                text: "RustRa1n is an independent graphical frontend for <a href='https://github.com/pwnerblu/surrealra1n'>surrealra1n</a>. It guides you through device checks, tethered boots and downgrades. RustRa1n is not affiliated with Apple."
            }
            CreditLine { text: "<a href='https://github.com/sanyafakelag'>sanyafakelag</a> — Creator &amp; Developer of <a href='https://github.com/sanyafakelag/RustRa1n'>RustRa1n</a>." }
            CreditLine { text: "<a href='https://github.com/pwnerblu'>pwnerblu</a> — Original surrealra1n Developer." }
            CreditLine { text: "<a href='https://github.com/pwnerblu/surrealra1n/graphs/contributors'>surrealra1n contributors</a> — Upstream Development &amp; Research." }
            CreditLine { text: "<a href='https://github.com/sqmrak'>sqmrak</a> — UI Inspiration (<a href='https://github.com/sqmrak/rust-ios-kit'>rust-ios-kit</a>)." }

            CreditLine { text: "<b>Upstream acknowledgements</b>" }
            CreditLine {
                text: "<a href='https://github.com/libimobiledevice'>libimobiledevice team</a>, <a href='https://github.com/tihmstar'>tihmstar</a>, <a href='https://github.com/LukeZGD'>LukeeGD/LukeZGD</a>, <a href='https://github.com/xerub'>xerub</a> and <a href='https://github.com/plooshi'>plooshi</a> — tools downloaded by surrealra1n."
            }
            CreditLine { text: "<a href='https://github.com/Mineek'>Mineek</a> — iPhone X restored patcher, openra1n and seprmvr64.<br><a href='https://github.com/verygenericname'>Nathan (verygenericname)</a> — <a href='https://github.com/verygenericname/SSHRD_Script'>SSHRD_Script</a>." }
            CreditLine { text: "<a href='https://github.com/kok3shidoll'>kok3shidoll</a> — <a href='https://github.com/kok3shidoll/daibutsu'>daibutsu</a>.<br><a href='https://github.com/TheRealClarity'>Clarity</a> — <a href='https://github.com/TheRealClarity/daibutsu'>daibutsu fork</a> and <a href='https://github.com/TheRealClarity/wtfis'>wtfis</a>." }
            CreditLine { text: "<a href='https://github.com/iSuns9'>iSuns9</a> — <a href='https://github.com/iSuns9/asr64_patcher'>asr64_patcher fork</a>.<br><a href='https://github.com/bodyc1m'>bodyc1m</a> — iPod touch 6 support and Arch Linux/Fedora port." }
        }

        SectionCard {
            Layout.fillWidth: true
            title: "Open Source Licenses"
            CreditLine { text: "<a href='https://www.apache.org/licenses/LICENSE-2.0'>Apache License 2.0</a> — RustRa1n and its original device renders, surrealra1n (© 2025 pwnerblu) and <a href='https://github.com/google/material-design-icons'>Material Symbols Rounded</a> by Google." }
            CreditLine { text: "<a href='https://opensource.org/license/mit'>MIT</a> — device frames adapted from <a href='https://github.com/pixelsign/html5-device-mockups'>html5-device-mockups</a> (© 2017 Angelos Arnis, Tomi Hiltunen), plist, portable-pty, rusb and zip." }
            CreditLine { text: "<b>MIT or Apache-2.0</b> — <a href='https://github.com/KDAB/cxx-qt'>CXX-Qt</a> (including cxx-qt-build and cxx-qt-lib), cxx, anyhow, chrono, directories, libc, pkg-config, regex, serde, serde_json, sha1 and sha2." }
            CreditLine { text: "<a href='https://www.qt.io/licensing/'>Qt 6 / QML licensing</a> · <a href='https://github.com/libusb/libusb'>libusb</a> · <a href='https://github.com/libimobiledevice/libimobiledevice'>libimobiledevice</a> · <a href='https://github.com/libimobiledevice/libirecovery'>libirecovery</a>" }
        }
    }
}
