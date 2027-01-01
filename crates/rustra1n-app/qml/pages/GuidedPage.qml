import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.rustra1n.ui 1.0

Item {
    id: view
    objectName: "guidedPage"
    readonly property bool boot: appWindow.guidedKey === "tethered_boot"
    readonly property bool failed: controller.operation_state === "Failed"
    readonly property bool running: controller.operation_active
    readonly property bool recognized: controller.prompt_active
    readonly property var history: JSON.parse(controller.stages_json || "[]")
    readonly property string question: controller.prompt_message
    readonly property bool recovery: recognized && controller.recovery_available
    readonly property bool verified: recovery && controller.device_mode === "Recovery" && matched
    readonly property bool chooseVersion: recognized && boot && /input the version you'd like to boot/i.test(question)
    readonly property bool dfu: recognized && /would you like instructions on how to do this/i.test(question) && controller.operation_stage === "Entering DFU mode"
    readonly property bool fallback: running && (controller.operation_interactive_fallback || (recognized && controller.prompt_kind === "menu" && choices.length === 0))
    readonly property var choices: {
        const options = JSON.parse(controller.prompt_options_json || "[]")
        if (!boot && appWindow.guidedKey !== "tethered_downgrade") return options
        if (options.some(x => x.endsWith(". Downgrade Options")))
            return options.filter(x => x.endsWith(". Downgrade Options"))
                .map(x => x.replace("Downgrade Options", boot ? "Open boot options" : "Open downgrade options"))
        if (options.some(x => x.endsWith(". Just Boot")))
            return options.filter(x => x.endsWith(boot ? ". Just Boot" : ". Restore (Tethered)"))
                .map(x => x.replace("Just Boot", "Start tethered boot").replace("Restore (Tethered)", "Choose downgrade files"))
        return options
    }
    readonly property string stage: controller.operation_stage
    readonly property string result: controller.operation_state
    readonly property bool cancelled: result === "Cancelled"
    readonly property bool stopping: stage === "Waiting for backend to stop"
    readonly property bool pendingBoot: !running && controller.boot_check === "waiting"
    readonly property bool matched: controller.session_device_matches
    readonly property bool waitingPwned: running && !recovery && !stopping && !controller.pwned_confirmed
        && (stage === "Waiting for Pwned DFU" || (boot && stage === "DFU detected") || controller.hardware_prompt)
    readonly property bool hardware: waitingPwned && controller.hardware_prompt
    readonly property bool compact: height < 575 || width < 770
    readonly property bool waitingDfu: ["Entering DFU mode","Get ready for DFU","Hold both buttons","Release power"].includes(stage)
    readonly property string usb: controller.operation_critical ? "USB checks paused"
        : !controller.device_connected ? "USB disconnected"
        : appWindow.sessionPhone.ecid && appWindow.sessionPhone.ecid !== "Unavailable" && !matched ? "Check device identity"
        : "USB · " + controller.device_mode
    onResultChanged: {
        if (!appWindow.guidedKey || visible) return
        if (["Failed", "Cancelled", "Completed", "Backend exited normally"].includes(result))
            appWindow.snack(controller.operation_name + " · " + result)
    }
    readonly property string headline: failed ? "Operation failed" : cancelled ? "Operation cancelled"
        : result === "Completed" ? "Operation completed"
        : recovery ? "Waiting for Recovery mode"
        : waitingPwned ? "Waiting for Pwned DFU" : label(stage)
    readonly property string guidance: {
        if (failed) {
            if (controller.operation_error === "Pwned DFU not detected")
                return "The backend could not confirm Pwned DFU. Check the hardware requirements and USB connection before retrying."
            if (controller.operation_error === "DFU not detected")
                return "The device did not enter DFU. Check USB and review the button guide before trying again."
            return "The backend stopped. Review Advanced Logs for the last message before you try again."
        }
        if (cancelled) return "The session stopped at your request. Check the device before starting again."
        if (stopping) return "Cancellation requested. Wait for the backend to exit."
        if (controller.operation_critical) return "Keep USB connected. The backend has exclusive access during this step."
        if (result === "Completed") return controller.boot_check === "confirmed"
            ? "Device boot confirmed. The same device returned in Normal mode with iOS " + controller.boot_choice + "."
            : "The backend reported completion and exited normally."
        if (result === "Backend exited normally") {
            if (pendingBoot) return "Checking for the original device in Normal mode with iOS " + controller.boot_choice + ". Keep it connected for up to two minutes."
            if (controller.boot_check === "version-mismatch") return "The connected device reported a different iOS version. Check the version on the device."
            if (controller.boot_check === "timeout") return "USB verification timed out. Check the device to see whether it started."
            if (boot && history.includes("Waiting for Pwned DFU") && !controller.pwned_confirmed) return "Pwned DFU was never confirmed. The device boot remains unverified."
            if (boot) return "Device boot unconfirmed. Check the device screen and installed version."
            return "The process exited without reporting a verified outcome. Check the result before continuing."
        }
        if (fallback) return "An unrecognized question needs your attention. Open Advanced Logs."
        if (waitingPwned) return ""
        if (!controller.device_connected && appWindow.sessionPhone.image)
            return "USB connection lost. Waiting for the original device. Check the cable if it does not reconnect."
        if (stage === "Pwned DFU detected") return "The backend confirmed Pwned DFU. Keep the device connected."
        if (waitingDfu) return "Follow the button guide for your device. Detection can take a few seconds."
        if (recognized) return "Review the requested action before continuing."
        if (stage === "Booting patched chain") return "The backend is sending boot files. Keep the USB cable attached."
        if (stage === "Finalizing") return "Waiting for the backend to finish and the device to report its mode."
        return "Keep the session open. RustRa1n will ask if it needs your input."
    }
    readonly property var timeline: {
        const labels = []
        for (const raw of history) {
            const item = label(raw)
            if (labels[labels.length-1] !== item) labels.push(item)
        }
        const rows = labels.map((name, i) => ({
            name: name,
            kind: name.endsWith("not detected") ? "error"
                : i === labels.length - 1 && running && !waitingPwned && !stopping ? "now"
                : name === "Waiting for Pwned DFU" && !labels.slice(i+1).includes("Pwned DFU detected") ? "observed"
                : name === "Waiting for DFU mode" && !labels.slice(i+1).includes("DFU detected") ? "observed"
                : name === "Backend exited normally" || name.endsWith("detected") || name.endsWith("confirmed") || name === "Operation completed" ? "done"
                : i === labels.length-1 && result !== "Completed" ? "observed" : "past"
        }))
        if (boot && (running || pendingBoot) && !stopping) {
            const plan = ["Preparing firmware","Waiting for DFU mode","DFU assistant","DFU detected","Waiting for Pwned DFU","Pwned DFU detected","Preparing device","Booting device","Finalizing","Backend exited normally","Device boot confirmed"]
            const latest = labels.reduce((idx, item) => Math.max(idx, plan.indexOf(item)), -1)
            for (const item of plan.slice(latest+1))
                rows.push({name:item,kind:"possible"})
        }
        return rows
    }
    function label(value) {
        return ({"Entering DFU mode":"Waiting for DFU mode", "Booting patched chain":"Booting device",
            "Get ready for DFU":"DFU assistant", "Hold both buttons":"DFU assistant", "Release power":"DFU assistant",
            "Patching firmware components":"Preparing firmware", "Restoring device firmware":"Restoring firmware"})[value] || value
    }
    function consolePage() { appWindow.currentPage = "operation" }
    onVisibleChanged: {
        if (visible && running && stage === "Get ready for DFU") appWindow.dfuGuideOpen = true
    }
    onStageChanged: {
        if (!appWindow.guidedKey) return
        if (stage === "Get ready for DFU" && controller.operation_active) appWindow.dfuGuideOpen = true
        else if (["DFU detected","Waiting for Pwned DFU","Pwned DFU detected","DFU not detected","Booting patched chain","Waiting for backend to stop"].includes(stage) || !controller.operation_active || controller.operation_critical)
            appWindow.dfuGuideOpen = false
    }
    onRunningChanged: if (!running && appWindow.guidedKey) appWindow.dfuGuideOpen = false
    onFallbackChanged: if (fallback && appWindow.guidedKey) appWindow.snack("Input needed. Open Advanced Logs to review the request.")
    onRecognizedChanged: {
        if (!recognized) { wait.stop(); elapsed = 0 }
    }
    property int elapsed: 0
    Timer {
        id: wait
        interval: 1000; repeat: true
        onTriggered: if (++view.elapsed >= 45 || view.verified || !view.recovery) stop()
    }
    readonly property bool awaiting: wait.running && ["Requesting","Waiting"].includes(controller.recovery_status) && !verified
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: view.compact ? 18 : 30
        spacing: view.compact ? 10 : 16
        RowLayout {
            spacing: 10
            Text {
                text: controller.operation_name
                Layout.fillWidth: true; elide: Text.ElideRight
                color: theme.textSecondary; font.pixelSize: 16
            }
            StatusBadge {
                text: view.usb
                showDot: true
                tone: controller.device_connected && view.matched ? "accent" : "warning"
            }
            Text { text: controller.operation_elapsed_text; color: theme.textSecondary; font.family: theme.fontMono }
        }
        Text {
            objectName: "progressHeadline"
            Layout.fillWidth: true; wrapMode: Text.Wrap
            text: view.headline
            color: view.failed ? theme.danger : view.result === "Completed" ? theme.success : theme.textPrimary
            font.pixelSize: view.compact ? 25 : 32
            font.weight: Font.DemiBold
        }
        RowLayout {
            Layout.fillWidth: true
            visible: view.running || view.pendingBoot
            Rectangle {
                id: track
                Layout.fillWidth: true; implicitHeight: 7; radius: 4; color: theme.accentSoft
                clip: true
                Rectangle {
                    id: fill
                    visible: !indefinite || !theme.reducedMotion
                    readonly property bool indefinite: controller.operation_progress < 0 || !view.running
                    height: parent.height; radius: 4; color: theme.accent
                    width: track.width * (indefinite ? 0.3 : Math.min(1,controller.operation_progress/100))
                    Behavior on width { NumberAnimation { duration: theme.motion(230) } }
                    NumberAnimation on x {
                        running: fill.indefinite && track.visible && !theme.reducedMotion
                        from: -fill.width; to: track.width; duration: 1600
                        easing.type: Easing.InOutSine; loops: Animation.Infinite
                        onRunningChanged: if (!running) fill.x=0
                    }
                }
            }
            Text {
                visible: !fill.indefinite
                text: "Current step  " + Math.round(controller.operation_progress) + "%"
                color: theme.accentText
            }
        }
        Text {
            visible: !!view.guidance
            Layout.fillWidth: true; wrapMode: Text.Wrap
            color: theme.textSecondary; font.pixelSize: 15
            text: view.guidance
        }
        PwnedDfuAssistant {
            visible: view.waitingPwned
            Layout.fillWidth: true; Layout.fillHeight: true
            phone: appWindow.sessionPhone
            matched: view.matched
        }
        RowLayout {
            visible: !view.waitingPwned
            Layout.fillWidth: true; Layout.fillHeight: true
            spacing: 22
            Rectangle {
                visible: !!appWindow.sessionPhone.image
                Layout.fillHeight: true
                Layout.preferredWidth: view.width * 0.32
                color: theme.surfaceAlt; radius: theme.radiusLg
                ColumnLayout {
                    anchors.fill: parent; anchors.margins: 16; spacing: 10
                    DevicePortrait {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        imageKey: appWindow.sessionPhone.image || ""
                    }
                    Text {
                        Layout.fillWidth: true; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
                        text: appWindow.deviceCaption(appWindow.sessionPhone)
                        textFormat: Text.PlainText; color: theme.textPrimary; font.weight: Font.DemiBold
                    }
                }
            }
            ColumnLayout {
                Layout.fillWidth: true; Layout.fillHeight: true
                Text {
                    text: view.boot && view.running ? "Session history and possible next steps" : "Session history"
                    color: theme.textSecondary; font.weight: Font.DemiBold
                }
                ListView {
                    id: stages
                    Layout.fillWidth: true; Layout.fillHeight: true; clip: true
                    model: view.timeline
                    ScrollBar.vertical: ScrollBar {}
                    onModelChanged: Qt.callLater(function() {
                        const i = view.timeline.findIndex(row => row.kind === "now" || row.kind === "possible")
                        if (i < 0) stages.positionViewAtEnd()
                        else stages.positionViewAtIndex(Math.max(0, i-2), ListView.Beginning)
                    })
                    delegate: RowLayout {
                        id: entry
                        required property var modelData
                        width: ListView.view.width; height: view.compact ? 34 : 43; spacing: 10
                        BusyIndicator { visible: entry.modelData.kind === "now" && !theme.reducedMotion; running: visible; Layout.preferredWidth: 22; Layout.preferredHeight: 22 }
                        SvgIcon {
                            visible: entry.modelData.kind !== "now" || theme.reducedMotion
                            name: ({done:"check_circle",past:"check",error:"error",possible:"chevron_right"})[entry.modelData.kind] || "info"
                            color: ({done:theme.success,error:theme.danger})[entry.modelData.kind] || theme.textSecondary
                            size: 22
                        }
                        Text {
                            Layout.fillWidth: true; elide: Text.ElideRight
                            text: entry.modelData.name
                            color: entry.modelData.kind === "possible" ? theme.textMuted : theme.textPrimary
                            font.pixelSize: 15
                            font.weight: entry.modelData.kind === "now" ? Font.DemiBold : Font.Normal
                        }
                    }
                }
            }
        }
        RowLayout {
            Layout.fillWidth: true
            AppButton {
                text: "Advanced Logs"; iconName: "activity"; compact: view.compact
                hint: "View the complete backend session or answer an unrecognized question."
                variant: view.fallback || view.failed ? "primary" : "ghost"
                onClicked: view.consolePage()
            }
            Item { Layout.fillWidth: true }
            AppButton { text: "DFU assistant"; compact: view.compact; visible: view.running && view.waitingDfu; onClicked: appWindow.dfuGuideOpen = true }
            AppButton {
                objectName: "cancelSession"
                text: view.stopping ? "Stopping…" : "Cancel"
                hint: controller.operation_critical ? "A critical step is in progress." : "Review the stop request before interrupting the backend."
                visible: view.running; enabled: !controller.operation_critical && !view.stopping
                compact: view.compact
                onClicked: appWindow.requestStop(false)
            }
            AppButton { visible: !view.running; text: "Overview"; variant: "primary"; onClicked: appWindow.currentPage="overview" }
        }
    }

    Popup {
        id: prompt
        objectName: "guidedPrompt"
        anchors.centerIn: parent
        modal: true; focus: true; padding: theme.dialogPadding
        closePolicy: Popup.NoAutoClose
        visible: view.visible && view.recognized && !view.hardware && !view.fallback && !appWindow.restoreConfirmation.visible && !appWindow.dfuGuideOpen && !appWindow.confirmationPopup.visible
        width: Math.min(600,view.width-32)
        height: Math.min(view.height-24, body.implicitHeight + 2 * padding)
        background: Rectangle { radius: theme.dialogRadius; color: theme.surface }
        Overlay.modal: Rectangle { color: theme.overlayBg }
        contentItem: Flickable {
            clip: true; contentHeight: body.implicitHeight; contentWidth: width
            ScrollBar.vertical: ScrollBar {}
            ColumnLayout {
                id: body
                width: parent.width; spacing: theme.dialogSpacing
                Text {
                    Layout.fillWidth: true; wrapMode: Text.Wrap; font.pixelSize: 22; font.weight: Font.DemiBold; color: theme.textPrimary
                    text: view.recovery ? "Enter Recovery mode" : view.dfu ? "Prepare for DFU mode" : view.chooseVersion ? "Confirm iOS version" : "Next step"
                }
                Text {
                    Layout.fillWidth: true; wrapMode: Text.Wrap; color: theme.textSecondary; font.pixelSize: 15
                    visible: view.recovery || view.dfu || view.chooseVersion
                    text: view.verified ? "3   Recovery confirmed for this device. Continue when you are ready for the DFU countdown."
                        : view.elapsed >= 45 ? "Recovery timed out. Check the cable and reconnect the same device."
                        : (view.recovery || view.chooseVersion) && controller.device_connected && !view.matched ? "Cannot confirm this device. Reconnect the original one and check its ECID."
                        : (view.recovery || view.chooseVersion) && !controller.device_connected ? "USB disconnected. Reconnect the original device to continue."
                        : view.recovery ? (view.awaiting ? "2   Waiting for the same device to reconnect in Recovery…"
                            : controller.recovery_issue || controller.recovery_status || "The backend needs Recovery before the timed DFU instructions.\n\n1   Unlock the device and trust this computer.\n2   Select Enter Recovery to restart it. Keep USB connected.\n3   Wait for RustRa1n to verify the device before continuing.")
                        : view.dfu ? "Use the button guide and keep the cable connected. The backend may first request Recovery mode."
                        : "Use the files selected for " + appWindow.sessionPhone.name + "."
                }
                BusyIndicator { visible: view.recovery && view.awaiting; running: visible && !theme.reducedMotion; Layout.alignment: Qt.AlignHCenter }
                AppButton {
                    objectName: "guidedAction"
                    visible: view.recovery || view.chooseVersion || view.dfu
                    enabled: !view.awaiting && (!view.chooseVersion || view.matched) && (!view.recovery || view.verified || (controller.device_mode === "Normal" && view.matched && !controller.recovery_issue))
                    text: view.recovery ? (view.verified ? "Continue" : view.awaiting ? "Waiting for Recovery…" : "Enter Recovery") : view.dfu ? "Start DFU assistant" : "Boot iOS " + controller.boot_choice
                    variant: "primary"
                    onClicked: {
                        if (view.recovery && !view.verified) {
                            view.elapsed=0
                            controller.enter_recovery()
                            wait.restart()
                        } else {
                            controller.send_operation_input(view.dfu ? "y" : view.chooseVersion ? controller.boot_choice : "",false)
                        }
                    }
                }
                PromptDialog {
                    active: view.recognized && !view.recovery && !view.chooseVersion && !view.dfu
                    kind: controller.prompt_kind
                    message: kind === "menu" ? (view.choices.length === 1 ? "Continue with the selected operation" : "Choose an action")
                        : /pwned successfully/i.test(view.question) ? "Separate hardware is required. Only continue once the backend’s hardware step has completed and the same device is reconnected."
                        : view.question
                    optionsJson: JSON.stringify(view.choices)
                    isSensitive: controller.prompt_sensitive
                    onRespond: (value, sensitive) => {
                        if (kind === "menu" && view.choices.some(x=>x.startsWith(value+". ") && /start restore|install ipad?os|install ios/i.test(x))) {
                            appWindow.confirmRestore(value)
                        } else controller.send_operation_input(value,sensitive)
                    }
                }
                RowLayout {
                    visible: controller.prompt_kind === "filepath"
                    AppButton { text: "Use target IPSW"; visible: controller.target_ipsw_valid; onClicked: controller.send_operation_input(controller.target_ipsw_path,false) }
                    AppButton { text: "Use base IPSW"; visible: controller.base_ipsw_valid; onClicked: controller.send_operation_input(controller.base_ipsw_path,false) }
                }
                RowLayout {
                    AppButton { text: "Advanced Logs"; variant: "ghost"; onClicked: view.consolePage() }
                    Item { Layout.fillWidth: true }
                    AppButton {
                        text: "Cancel"; visible: !controller.operation_critical
                        onClicked: appWindow.requestStop(false)
                    }
                }
            }
        }
    }
}
