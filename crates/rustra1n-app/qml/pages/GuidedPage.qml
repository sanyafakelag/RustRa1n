import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.rustra1n.ui 1.0

Item {
    id: view
    readonly property bool boot: appWindow.guidedKey === "tethered_boot"
    readonly property bool failed: controller.operation_state === "Failed"
    readonly property bool running: controller.operation_active
    readonly property bool recognized: controller.prompt_active
    readonly property var history: JSON.parse(controller.stages_json || "[]")
    readonly property string question: controller.prompt_message
    readonly property bool recovery: recognized && /once device is in recovery/i.test(question)
    readonly property bool verified: controller.device_mode === "Recovery" && appWindow.matchesPhone(appWindow.sessionPhone)
    readonly property bool chooseVersion: recognized && boot && /input the version you'd like to boot/i.test(question)
    readonly property bool dfu: recognized && /would you like instructions on how to do this/i.test(question) && controller.operation_stage === "Entering DFU mode"
    readonly property bool fallback: running && (controller.operation_interactive_fallback || (recognized && controller.prompt_kind === "menu" && choices.length === 0))
    readonly property var choices: {
        const options = JSON.parse(controller.prompt_options_json || "[]")
        if (options.some(x => x.endsWith(". Downgrade Options")))
            return options.filter(x => x.endsWith(". Downgrade Options"))
        if (options.some(x => x.endsWith(". Just Boot")))
            return options.filter(x => x.endsWith(boot ? ". Just Boot" : ". Restore (Tethered)"))
        return options
    }
    function label(value) {
        return ({"Entering DFU mode":"Waiting for DFU mode", "Booting patched chain":"Booting device",
            "Exploiting bootrom (pwndfu)":"Preparing the device", "Patching firmware components":"Preparing firmware",
            "Restoring device firmware":"Restoring firmware"})[value] || value
    }
    function consolePage() { appWindow.currentPage = "operation" }
    readonly property string stage: controller.operation_stage
    onStageChanged: if (appWindow.guidedKey && stage === "Get ready for DFU") appWindow.dfuGuideOpen = true
    onFailedChanged: if (failed && appWindow.guidedKey) {
        appWindow.dfuGuideOpen=false
        appWindow.currentPage="guided"
    }
    onFallbackChanged: if (fallback && appWindow.guidedKey) appWindow.snack("Input needed. Open Console to review the request.")
    onRecognizedChanged: {
        warning.close()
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
        anchors.margins: 26
        spacing: 14
        RowLayout {
            Text { text: view.boot ? "Tethered Boot" : "Tethered Downgrade"; color: theme.textSecondary; font.pixelSize: 17 }
            Item { Layout.fillWidth: true }
            Text { text: controller.operation_elapsed_text; color: theme.textSecondary; font.family: theme.fontMono }
        }
        Text {
            Layout.fillWidth: true; wrapMode: Text.Wrap
            text: view.failed ? "The session stopped" : view.label(controller.operation_stage)
            color: view.failed ? theme.danger : theme.textPrimary
            font.pixelSize: 28; font.weight: Font.DemiBold
        }
        Rectangle {
            id: track
            Layout.fillWidth: true; implicitHeight: 8; radius: 4; color: theme.accentSoft
            visible: view.running
            clip: true
            Rectangle {
                id: fill
                readonly property bool indefinite: controller.operation_progress < 0
                height: parent.height; radius: 4; color: theme.accent
                width: track.width * (indefinite ? 0.3 : Math.min(1,controller.operation_progress/100))
                Behavior on width { NumberAnimation { duration: 230 } }
                NumberAnimation on x {
                    running: fill.indefinite && track.visible
                    from: -fill.width; to: track.width; duration: 1600
                    easing.type: Easing.InOutSine; loops: Animation.Infinite
                    onRunningChanged: if (!running) fill.x=0
                }
            }
        }
        Text {
            Layout.fillWidth: true; wrapMode: Text.Wrap
            color: theme.textSecondary
            text: view.failed ? "Check the USB connection and review the technical details before trying again. " + controller.operation_error
                : view.fallback ? "The backend needs an answer in Console."
                : controller.operation_state === "Completed" ? "The backend exited normally. Check the result on your device."
                : controller.operation_critical ? "Keep the cable connected. Do not interrupt this step."
                : controller.operation_state + (view.running && controller.operation_progress >= 0 ? "   ·   "+Math.round(controller.operation_progress)+"%" : "")
        }
        ListView {
            Layout.fillWidth: true; Layout.fillHeight: true; clip: true
            model: view.history
            onCountChanged: Qt.callLater(positionViewAtEnd)
            delegate: RowLayout {
                required property int index
                required property string modelData
                readonly property bool current: index === view.history.length-1
                width: ListView.view.width; height: 48; spacing: 14
                BusyIndicator { visible: parent.current && view.running; running: visible; Layout.preferredWidth: 24; Layout.preferredHeight: 24 }
                SvgIcon {
                    visible: !parent.current || !view.running
                    name: !parent.current ? "check_circle" : "info"
                    color: !parent.current ? theme.success : view.failed ? theme.danger : theme.textSecondary
                    size: 24
                }
                Text { text: view.label(parent.modelData); color: theme.textPrimary; font.pixelSize: 16 }
                Item { Layout.fillWidth: true }
            }
        }
        RowLayout {
            Layout.fillWidth: true
            AppButton {
                text: view.failed ? "View technical details" : "Console"
                variant: view.fallback ? "primary" : "ghost"
                onClicked: view.consolePage()
            }
            Item { Layout.fillWidth: true }
            AppButton { text: "DFU assistant"; visible: view.running && controller.operation_stage.includes("DFU"); onClicked: appWindow.dfuGuideOpen = true }
            AppButton { text: "Stop session"; visible: view.running && !controller.operation_critical; onClicked: appWindow.requestStop(false) }
        }
    }

    Popup {
        id: prompt
        objectName: "guidedPrompt"
        anchors.centerIn: parent
        modal: true; focus: true; padding: 20
        closePolicy: Popup.NoAutoClose
        visible: view.visible && view.recognized && !view.fallback && !appWindow.dfuGuideOpen
        width: Math.min(600,view.width-32)
        height: Math.min(view.height-24, body.implicitHeight+40)
        background: Rectangle { radius: 22; color: theme.surface }
        Overlay.modal: Rectangle { color: theme.overlayBg }
        contentItem: Flickable {
            clip: true; contentHeight: body.implicitHeight; contentWidth: width
            ScrollBar.vertical: ScrollBar {}
            ColumnLayout {
                id: body
                width: parent.width; spacing: 16
                Text {
                    Layout.fillWidth: true; wrapMode: Text.Wrap; font.pixelSize: 22; font.weight: Font.DemiBold; color: theme.textPrimary
                    text: view.recovery ? "Enter Recovery mode" : view.dfu ? "Prepare for DFU mode" : view.chooseVersion ? "Confirm iOS version" : "Next step"
                }
                Text {
                    Layout.fillWidth: true; wrapMode: Text.Wrap; color: theme.textSecondary; font.pixelSize: 15
                    visible: view.recovery || view.dfu || view.chooseVersion
                    text: view.verified ? "Recovery confirmed for this device. Continue to start the DFU countdown."
                        : view.elapsed >= 45 ? "Recovery timed out. Check the cable and reconnect the same device."
                        : view.recovery && controller.device_connected && !appWindow.matchesPhone(appWindow.sessionPhone) ? "Cannot confirm this device. Reconnect the original one and check its ECID."
                        : view.recovery ? (view.awaiting ? (controller.device_connected ? "Waiting for Recovery…" : "USB disconnected. Waiting for the same device to reconnect…")
                            : controller.recovery_status || "Restart the connected device in Recovery mode. Leave the USB cable attached. Continue becomes available after detection.")
                        : view.dfu ? "Use the button guide and keep the cable connected. The backend may first request Recovery mode."
                        : "Use the files selected for " + appWindow.sessionPhone.name + "."
                }
                BusyIndicator { visible: view.recovery && view.awaiting; running: visible; Layout.alignment: Qt.AlignHCenter }
                AppButton {
                    objectName: "guidedAction"
                    visible: view.recovery || view.chooseVersion || view.dfu
                    enabled: !view.awaiting && (!view.recovery || view.verified || (controller.device_mode === "Normal" && appWindow.matchesPhone(appWindow.sessionPhone)))
                    text: view.recovery ? (view.verified ? "Continue" : "Enter Recovery") : view.dfu ? "Start DFU assistant" : "Boot iOS " + controller.boot_choice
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
                            warning.answer=value
                            warning.open()
                        } else controller.send_operation_input(value,sensitive)
                    }
                }
                RowLayout {
                    visible: controller.prompt_kind === "filepath"
                    AppButton { text: "Use target IPSW"; visible: controller.target_ipsw_valid; onClicked: controller.send_operation_input(controller.target_ipsw_path,false) }
                    AppButton { text: "Use base IPSW"; visible: controller.base_ipsw_valid; onClicked: controller.send_operation_input(controller.base_ipsw_path,false) }
                }
                RowLayout {
                    AppButton { text: "Console"; variant: "ghost"; onClicked: view.consolePage() }
                    Item { Layout.fillWidth: true }
                    AppButton {
                        text: "Cancel"; visible: !controller.operation_critical
                        onClicked: { view.consolePage(); appWindow.requestStop(false) }
                    }
                }
            }
        }
    }
    ConfirmDestructiveDialog {
        id: warning
        property string answer
        title: "Start restore?"
        message: "This can erase all data. Check your backup and the files selected in the backend before continuing."
        confirmLabel: "Start restore"
        onConfirmed: controller.send_operation_input(answer,false)
    }
}
