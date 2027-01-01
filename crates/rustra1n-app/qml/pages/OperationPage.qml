import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import QtQuick.Dialogs
import org.rustra1n.ui 1.0

Item {
    id: root
    function reply(value, sensitive) {
        if (controller.prompt_active && controller.prompt_kind === "menu" &&
            JSON.parse(controller.prompt_options_json).some(x => x.startsWith(value.trim()+". ") && /start restore|install ipad?os|install ios/i.test(x)))
            appWindow.confirmRestore(value)
        else controller.send_operation_input(value, sensitive)
    }
    signal requestForceAbort

    readonly property bool isCritical: controller.operation_critical
    readonly property bool hasRealProgress: controller.operation_progress >= 0

    FileDialog {
        id: saveLogDialog
        title: "Save Session Log"
        fileMode: FileDialog.SaveFile
        defaultSuffix: "log"
        nameFilters: ["Log files (*.log)", "Text files (*.txt)"]
        onAccepted: controller.export_logs(selectedFile.toString())
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 24
        spacing: 14

        // Header status strip
        SectionCard {
            Layout.fillWidth: true
            padding: 6
            contentSpacing: 10

            RowLayout {
                Layout.fillWidth: true
                spacing: 10

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 2
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 8
                        Text {
                            text: "Advanced Logs"
                            Layout.minimumWidth: implicitWidth
                            color: theme.textPrimary
                            font.pixelSize: root.width < 740 ? 21 : 26
                            font.weight: Font.DemiBold
                        }
                        StatusBadge {
                            text: controller.operation_state
                            tone: {
                                if (controller.operation_state === "Completed")
                                    return "success";
                                if (controller.operation_state === "Failed" || controller.operation_state === "Cancelled")
                                    return "danger";
                                if (controller.operation_state === "Waiting for Input")
                                    return "warning";
                                if (controller.operation_state === "Running")
                                    return "accent";
                                return "neutral";
                            }
                            showDot: true
                        }
                        StatusBadge {
                            visible: root.isCritical && controller.operation_active
                            text: "Protected"
                            tone: "danger"
                        }
                    }

                    Text {
                        text: controller.operation_state === "Idle" && !appWindow.allowed("interactive") ? appWindow.reason("interactive") : controller.operation_stage + (controller.operation_expected_flow.length > 0 ? ("  ·  Menu path: " + controller.operation_expected_flow) : "")
                        color: theme.textSecondary
                        font.pixelSize: 14
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }
                }

                // Elapsed time + device mode
                ColumnLayout {
                    spacing: 2
                    Layout.alignment: Qt.AlignRight | Qt.AlignTop
                    Text {
                        text: controller.operation_elapsed_text + "  " + controller.exit_status
                        color: theme.textPrimary
                        font.family: theme.fontMono
                        font.pixelSize: 14
                        font.weight: Font.DemiBold
                        horizontalAlignment: Text.AlignRight
                        Layout.fillWidth: true
                    }
                    Text {
                        text: "USB: " + controller.device_mode
                        color: theme.textMuted
                        font.pixelSize: 13
                        horizontalAlignment: Text.AlignRight
                        Layout.fillWidth: true
                    }
                }
            }

            // Real progress bar OR indeterminate busy indicator (never faked with a timer!)
            RowLayout {
                Layout.fillWidth: true
                spacing: 10

                ProgressBar {
                    Layout.fillWidth: true
                    from: 0
                    to: 100
                    indeterminate: controller.operation_active && !root.hasRealProgress
                    value: root.hasRealProgress ? controller.operation_progress : 0

                    background: Rectangle {
                        implicitHeight: 6
                        radius: 3
                        color: theme.surfaceAlt
                        border.color: theme.border
                        border.width: 1
                    }

                    contentItem: Item {
                        implicitHeight: 6
                        clip: true

                        Rectangle {
                            id: detBar
                            Behavior on width {
                                NumberAnimation {
                                    duration: theme.motion(210)
                                    easing.type: Easing.OutCubic
                                }
                            }
                            visible: !(controller.operation_active && !root.hasRealProgress)
                            width: parent.width * Math.max(0, Math.min(1, controller.operation_progress / 100))
                            height: parent.height
                            radius: 3
                            color: controller.operation_state === "Failed" ? theme.danger : (controller.operation_state === "Completed" ? theme.success : theme.accent)
                        }

                        Rectangle {
                            id: indBar
                            visible: controller.operation_active && !root.hasRealProgress && !theme.reducedMotion
                            width: parent.width * 0.28
                            height: parent.height
                            radius: 3
                            color: theme.accent
                            SequentialAnimation on x {
                                running: indBar.visible
                                loops: Animation.Infinite
                                NumberAnimation {
                                    from: -parent.width * 0.28
                                    to: parent.width
                                    duration: 1250
                                    easing.type: Easing.InOutQuad
                                }
                            }
                        }
                    }
                }

                Text {
                    text: root.hasRealProgress ? Math.round(controller.operation_progress) + "%" : (controller.operation_active ? "Indeterminate" : (controller.operation_state === "Completed" ? "Done" : "—"))
                    color: theme.textSecondary
                    font.family: theme.fontMono
                    font.pixelSize: 13
                    Layout.preferredWidth: 108
                    horizontalAlignment: Text.AlignRight
                }
            }

            // Action Controls
            RowLayout {
                Layout.fillWidth: true
                spacing: 8

                Text {
                    visible: controller.operation_error.length > 0
                    text: controller.operation_error
                    color: theme.danger
                    font.pixelSize: 14
                    Layout.fillWidth: true
                    elide: Text.ElideRight
                }
                Item {
                    Layout.fillWidth: controller.operation_error.length === 0
                }

                AppButton {
                    visible: !!appWindow.guidedKey
                    text: "Progress"
                    compact: true
                    hint: "Return to the guided session and device status."
                    onClicked: appWindow.currentPage = "guided"
                }
                AppButton {
                    text: "Start interactive session"
                    iconName: "sshrd"
                    variant: "primary"
                    compact: true
                    visible: !controller.operation_active
                    enabled: appWindow.allowed("interactive")
                    onClicked: appWindow.openConfirm("interactive", "Open interactive session?", "Manual selections in the backend menu can erase device data. Guided file checks do not apply to manual menu choices.", "Open session")
                }

                AppButton {
                    text: root.isCritical || controller.operation_stage === "Waiting for backend to stop" ? "Force stop…" : "Cancel operation"
                    iconName: root.isCritical ? "lock" : "x"
                    variant: "danger"
                    compact: true
                    visible: controller.operation_active
                    onClicked: {
                        if (root.isCritical || controller.operation_stage === "Waiting for backend to stop") {
                            root.requestForceAbort();
                        } else {
                            appWindow.requestStop(false);
                        }
                    }
                }
            }
        }

        // Graphical Prompt Dialog for recognized surrealra1n prompts
        PromptDialog {
            active: controller.prompt_active
            kind: controller.prompt_kind
            message: controller.prompt_message
            optionsJson: controller.prompt_options_json
            isSensitive: controller.prompt_sensitive
            onRespond: (val, sensitive) => root.reply(val, sensitive)
        }

        // Embedded Interactive PTY Console
        TerminalView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            outputText: controller.operation_output
            inputEnabled: controller.operation_active && controller.operation_stage !== "Waiting for backend to stop"
            interactiveFallback: controller.operation_interactive_fallback
            passwordMode: controller.prompt_active && controller.prompt_sensitive
            onSendCommand: text => root.reply(text, controller.prompt_active && controller.prompt_sensitive)
            onCopyRequested: value => appWindow.copyText(value)
            onSaveRequested: saveLogDialog.open()
        }
    }
}
