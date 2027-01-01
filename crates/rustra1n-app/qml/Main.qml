import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.rustra1n.ui 1.0

ApplicationWindow {
    id: appWindow
    visible: true
    width: Math.min(1152, Screen.desktopAvailableWidth || 1152)
    height: Math.min(800, Screen.desktopAvailableHeight || 800)
    minimumWidth: 800
    minimumHeight: 560
    title: "RustRa1n"
    color: theme.windowBg
    font.pixelSize: 14
    palette.text: theme.textPrimary
    palette.base: theme.surfaceAlt
    palette.button: theme.surfaceAlt
    palette.buttonText: theme.textPrimary
    palette.window: theme.surface
    palette.windowText: theme.textPrimary
    palette.highlight: theme.accent
    palette.highlightedText: theme.primaryForeground
    palette.placeholderText: theme.textMuted
    property string currentPage: "overview"
    property bool dfuGuideOpen: false
    readonly property alias confirmationPopup: confirmation
    readonly property alias restoreConfirmation: restoreWarning
    property string guidedKey: ""
    property var sessionPhone: ({})
    function phone() {
        return {product:controller.device_product_type, image:controller.device_image_key,
                name:controller.device_model_name, ecid:controller.device_ecid}
    }
    function deviceCaption(phone) {
        const name = phone.name !== "Unavailable" ? phone.name : ""
        const model = phone.product !== "Unavailable" ? phone.product : ""
        return [name, model !== name ? model : ""].filter(Boolean).join("  ·  ")
    }
    function matchesPhone(phone) {
        function normalized(s) { return String(s).toLowerCase().replace(/^0x/,"").replace(/^0+/,"") }
        return /^[a-f0-9]+$/.test(normalized(phone.ecid)) && normalized(phone.ecid) === normalized(controller.device_ecid)
    }
    property string pendingOpKey
    property string confirmedDevice
    readonly property string deviceIdentity: [controller.device_mode, controller.device_ecid, controller.device_udid, controller.device_product_type].join("|")
    readonly property var actions: JSON.parse(controller.action_status)
    readonly property alias backend: controller
    Theme {
        id: theme
        dark: controller.setting_theme !== "light"
        key: controller.setting_accent
    }
    RustRa1nController {
        id: controller
        onNotificationChanged: if (notification)
            appWindow.snack(notification)
    }
    Timer {
        interval: 180
        running: true
        repeat: true
        onTriggered: controller.poll_state()
    }
    onClosing: event => {
        if (controller.operation_active) {
            event.accepted = false;
            currentPage = guidedKey ? "guided" : "operation";
            snack("Stop the backend safely before closing RustRa1n.");
        }
    }
    function allowed(key) {
        return !controller.operation_active && !!actions[key] && actions[key].allowed;
    }
    function reason(key) {
        if (controller.operation_active) return "A session is running. Open Progress to review it."
        return actions[key] ? actions[key].summary : "Compatibility unknown";
    }
    function openConfirm(key, title, message, label) {
        if (!allowed(key)) {
            snack(reason(key));
            return;
        }
        confirmedDevice = deviceIdentity;
        pendingOpKey = key;
        confirmation.title = title;
        const warning = actions[key].level === "warning" ? [reason(key), actions[key].details].filter(Boolean).join("\n") : ""
        confirmation.message = message + (["tethered_downgrade","restore_blobs","restore_a7_1033"].includes(key) ? "\n\nUse the same files if the backend asks again." : "") + (warning ? "\n\n" + warning : "")
        confirmation.confirmLabel = label || "Open session";
        confirmation.launching = true;
        confirmation.force = false;
        confirmation.open();
    }
    function confirmRestore(value) {
        restoreWarning.answer = value
        restoreWarning.open()
    }
    function requestStop(force) {
        if (!controller.operation_active || (controller.operation_critical && !force)) return
        pendingOpKey = "";
        confirmation.launching = false;
        confirmation.force = force;
        confirmation.title = force ? "Force termination?" : "Cancel this operation?";
        confirmation.message = force ? "Interrupting a restore may leave the device unusable. Allow the backend to finish whenever possible." : "RustRa1n will ask the backend to stop. Keep the device connected until the session ends.";
        confirmation.confirmLabel = force ? "Force stop" : "Stop session";
        confirmation.open();
    }
    function snack(value) {
        toastLabel.text = value;
        toastTimer.restart();
    }
    TextEdit {
        id: clipboard
        visible: false
        textFormat: TextEdit.PlainText
    }
    function copyText(value) {
        if (!value)
            return;
        clipboard.text = value;
        clipboard.selectAll();
        clipboard.copy();
        clipboard.clear();
        snack("Copied to clipboard");
    }

    Rectangle {
        objectName: "appContent"
        anchors.fill: parent
        color: theme.windowBg
        ColumnLayout {

            anchors.fill: parent
            spacing: 0
            RowLayout {
                Layout.fillWidth: true
                Layout.preferredHeight: 66
                Layout.leftMargin: 30
                Layout.rightMargin: 18
                spacing: 10
                Image {
                    objectName: "applicationLogo"
                    Layout.preferredWidth: 40
                    Layout.preferredHeight: 40
                    source: "qrc:/assets/rustra1n.svg"
                    sourceSize: Qt.size(96, 96)
                    fillMode: Image.PreserveAspectFit
                    mipmap: true
                    Accessible.ignored: true
                }
                Text {
                    text: "RustRa1n"
                    font.pixelSize: 23
                    font.weight: Font.DemiBold
                    font.letterSpacing: -0.5
                    color: theme.textPrimary
                }
                Text {
                    text: Qt.application.version
                    font.pixelSize: 13
                    color: theme.textMuted
                }
                Item {
                    Layout.fillWidth: true
                }
                AppButton {
                    visible: controller.operation_active
                    text: controller.operation_state + "  " + controller.operation_elapsed_text
                    compact: true
                    onClicked: appWindow.currentPage = guidedKey ? "guided" : "operation"
                }
                Text {
                    visible: appWindow.currentPage !== "overview" && !controller.operation_active
                    text: controller.device_connected ? controller.device_model_name : "Waiting for USB"
                    textFormat: Text.PlainText
                    Layout.maximumWidth: 188
                    elide: Text.ElideRight
                    color: theme.textSecondary
                }
                StatusBadge {
                    visible: appWindow.currentPage !== "overview" && controller.device_connected
                    text: controller.device_mode
                    showDot: true
                    tone: controller.device_mode === "Normal" ? "success" : "warning"
                }
                AppButton {
                    iconName: "refresh"
                    variant: "ghost"
                    hint: "Refresh USB"
                    enabled: !controller.operation_active
                    onClicked: {
                        controller.refresh_device();
                        appWindow.snack("USB information refreshed");
                    }
                }
                SvgIcon {
                    name: theme.dark ? "moon" : "sun"
                    size: 19
                    color: theme.textSecondary
                }
                AppSwitch {
                    objectName: "headerTheme"
                    Accessible.name: "Dark theme"
                    hint: "Use the dark theme throughout RustRa1n."
                    checked: theme.dark
                    onToggled: controller.set_theme(checked ? "dark" : "light")
                }
            }
            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.bottomMargin: 14
                Layout.rightMargin: 14
                spacing: 0
                Sidebar {
                    Layout.fillHeight: true
                    currentPage: appWindow.currentPage === "guided" ? "operation" : appWindow.currentPage
                    operationActive: controller.operation_active
                    onNavigate: pageId => appWindow.currentPage = pageId === "operation" && appWindow.guidedKey ? "guided" : pageId
                }
                Rectangle {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    color: theme.surface
                    radius: 22
                    Behavior on color {
                        ColorAnimation {
                            duration: theme.motion(180)
                        }
                    }
                    Item {
                        anchors.fill: parent
                        anchors.margins: 6
                        clip: true
                        OverviewPage {
                            anchors.fill: parent
                            enabled: opacity === 1
                            visible: opacity > 0
                            opacity: appWindow.currentPage === "overview" ? 1 : 0
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: theme.motion(130)
                                }
                            }
                            onNavigate: p => {
                                appWindow.currentPage = p;
                            }
                            onOpenDfuGuide: appWindow.dfuGuideOpen = true
                        }

                        DowngradePage {
                            anchors.fill: parent
                            enabled: opacity === 1
                            visible: opacity > 0
                            opacity: appWindow.currentPage === "downgrade" ? 1 : 0
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: theme.motion(130)
                                }
                            }
                            onRequestConfirm: (k, t, m) => appWindow.openConfirm(k, t, m, "Start downgrade")
                            onOpenDfuGuide: appWindow.dfuGuideOpen = true
                            onNavigate: p => {
                                appWindow.currentPage = p;
                            }
                        }

                        BootPage {
                            anchors.fill: parent
                            enabled: opacity === 1
                            visible: opacity > 0
                            opacity: appWindow.currentPage === "boot" ? 1 : 0
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: theme.motion(130)
                                }
                            }
                            onOpenDfuGuide: appWindow.dfuGuideOpen = true
                            onStartBoot: {
                                appWindow.openConfirm("tethered_boot", "Review tethered boot", "Start " + controller.device_model_name + " with iOS " + controller.boot_choice + "?\n\nUse files prepared for this device. Keep the USB cable connected and follow the prompts.", "Start boot");
                            }
                        }

                        RestorePage {
                            anchors.fill: parent
                            enabled: opacity === 1
                            visible: opacity > 0
                            opacity: appWindow.currentPage === "restore" ? 1 : 0
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: theme.motion(130)
                                }
                            }
                            onRequestConfirm: (k, t, m) => appWindow.openConfirm(k, t, m, "Start restore")
                            onOpenDfuGuide: appWindow.dfuGuideOpen = true
                        }

                        SshrdPage {
                            anchors.fill: parent
                            enabled: opacity === 1
                            visible: opacity > 0
                            opacity: appWindow.currentPage === "sshrd" ? 1 : 0
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: theme.motion(130)
                                }
                            }
                            onStartSshrd: {
                                appWindow.openConfirm("sshrd_a12", "Open SSH ramdisk session?", "Review the ramdisk files for " + controller.device_model_name + " before continuing.", "Open session");
                            }
                        }

                        IpswPage {
                            anchors.fill: parent
                            enabled: opacity === 1
                            visible: opacity > 0
                            opacity: appWindow.currentPage === "ipsw" ? 1 : 0
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: theme.motion(130)
                                }
                            }
                        }

                        GuidedPage {
                            anchors.fill: parent
                            visible: appWindow.currentPage === "guided"
                        }
                        OperationPage {
                            anchors.fill: parent
                            enabled: opacity === 1
                            visible: opacity > 0
                            opacity: appWindow.currentPage === "operation" ? 1 : 0
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: theme.motion(130)
                                }
                            }
                            onRequestForceAbort: appWindow.requestStop(true)
                        }

                        ToolsPage {
                            anchors.fill: parent
                            enabled: opacity === 1
                            visible: opacity > 0
                            opacity: appWindow.currentPage === "tools" ? 1 : 0
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: theme.motion(130)
                                }
                            }
                            onRequestConfirm: (k, t, m) => appWindow.openConfirm(k, t, m, "Confirm")
                        }

                        SettingsPage {
                            anchors.fill: parent
                            enabled: opacity === 1
                            visible: opacity > 0
                            opacity: appWindow.currentPage === "settings" ? 1 : 0
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: theme.motion(130)
                                }
                            }
                            onRequestConfirm: (k, t, m) => appWindow.openConfirm(k, t, m, "Confirm")
                        }
                    }
                }
            }
        }
    }
    readonly property alias dfuPopup: dfuPopup
    DfuGuideModal {
        id: dfuPopup
        visible: appWindow.dfuGuideOpen
        deviceMode: controller.device_mode
        onClosed: appWindow.dfuGuideOpen = false
    }
    ConfirmDestructiveDialog {
        id: restoreWarning
        property string answer
        title: "Start restore?"
        message: "This can erase all data. Check your backup and the files selected in the backend before continuing."
        confirmLabel: "Start restore"
        onConfirmed: controller.send_operation_input(answer, false)
    }
    Connections {
        target: controller
        function onPrompt_activeChanged() { if (!controller.prompt_active) restoreWarning.close() }
        function onOperation_activeChanged() {
            if (!controller.operation_active && !confirmation.launching) confirmation.close()
        }
    }
    ConfirmDestructiveDialog {
        id: confirmation
        objectName: "confirmation"
        bootReview: launching && appWindow.pendingOpKey === "tethered_boot"
        onConfirmed: {
            if (!launching) {
                controller.cancel_operation(force);
                return;
            }
            if (appWindow.confirmedDevice !== appWindow.deviceIdentity || !appWindow.allowed(appWindow.pendingOpKey)) {
                appWindow.snack("Conditions changed. Review the operation again.");
                return;
            }
            const phone = appWindow.phone()
            if (controller.start_operation(appWindow.pendingOpKey)) {
                appWindow.sessionPhone = phone
                appWindow.guidedKey = pendingOpKey === "interactive" ? "" : pendingOpKey
                appWindow.currentPage = appWindow.guidedKey ? "guided" : "operation"
            }
        }
    }
    Timer {
        id: toastTimer
        interval: 4100
    }
    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: toastTimer.running ? 30 : 14
        Behavior on anchors.bottomMargin {
            NumberAnimation {
                duration: theme.motion(170)
            }
        }
        opacity: toastTimer.running ? 1 : 0
        Behavior on opacity {
            NumberAnimation {
                duration: theme.controlTime
            }
        }
        z: 150
        width: Math.min(parent.width - 80, toastLabel.implicitWidth + 46)
        height: toastLabel.implicitHeight + 28
        color: theme.textPrimary
        radius: 12
        Text {
            id: toastLabel
            anchors.centerIn: parent
            width: parent.width - 40
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            color: theme.surface
            font.pixelSize: 14
        }
    }
}
