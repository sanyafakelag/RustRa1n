import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import org.rustra1n.ui 1.0

Item {
    id: assistant
    objectName: "pwnedAssistant"
    required property var phone
    required property bool matched
    readonly property bool external: controller.hardware_prompt || /^(iPhone1[12]|iPad1[12]),/.test(phone.product || "")
    readonly property bool connected: controller.device_connected
    readonly property bool canCheck: connected && matched && (controller.device_mode === "DFU" || controller.device_mode === "Pwned DFU")


    Rectangle {
        id: portrait
        width: assistant.width * 0.39
        height: parent.height
        radius: theme.radiusLg
        color: theme.surfaceAlt
        Text {
            id: caption
            objectName: "sessionDeviceCaption"
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 16
            anchors.horizontalCenter: parent.horizontalCenter
            width: parent.width - 32
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: appWindow.deviceCaption(assistant.phone)
            color: theme.textPrimary
            font.weight: Font.DemiBold
        }
        Item {
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: caption.top
            anchors.margins: 16
            anchors.bottomMargin: 10
            SequentialAnimation on scale {
                running: !theme.reducedMotion && assistant.visible && !controller.pwned_confirmed
                loops: Animation.Infinite
                NumberAnimation { from: 0.965; to: 1; duration: 1400; easing.type: Easing.InOutSine }
                NumberAnimation { from: 1; to: 0.965; duration: 1400; easing.type: Easing.InOutSine }
            }
            DevicePortrait {
                anchors.fill: parent
                imageKey: assistant.phone.image || ""
            }
        }
    }

    Flickable {
        anchors.left: portrait.right
        anchors.leftMargin: assistant.width < 720 ? 16 : 32
        anchors.right: parent.right
        height: parent.height
        clip: true
        contentWidth: width
        contentHeight: instructions.implicitHeight
        ScrollBar.vertical: ScrollBar {}
        ColumnLayout {
            id: instructions
            width: parent.width - 12
            y: Math.max(0, (parent.height - implicitHeight) / 2)
            spacing: assistant.height < 330 ? 8 : 16
            RowLayout {
                SvgIcon {
                    name: assistant.connected ? "usb" : "usb_off"
                    color: assistant.canCheck ? theme.success : theme.warning
                    size: 24
                }
                Text {
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    text: !assistant.connected ? "USB disconnected" : !assistant.matched ? "Device identity unverified"
                        : assistant.canCheck ? "DFU detected over USB" : "USB connected · " + controller.device_mode
                    color: theme.textPrimary
                    font.pixelSize: 17
                    font.weight: Font.DemiBold
                }
            }
            Text {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: theme.textSecondary
                font.pixelSize: 15
                text: !assistant.connected ? "Waiting for the original device to reconnect. The session is still open."
                    : !assistant.matched ? "Reconnect the device you started with. RustRa1n checks its ECID before accepting a reply."
                    : "The backend checks this mode separately. Normal DFU alone cannot confirm it."
            }
            Text {
                visible: assistant.external
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: theme.textPrimary
                font.pixelSize: 15
                text: controller.hardware_prompt
                    ? "This step requires external hardware. Check the upstream requirements for the Raspberry Pi Pico. Request verification only when the original device is connected again."
                    : "Some A12/A13 workflows require a Raspberry Pi Pico. Wait for the backend to report whether external hardware is needed."
            }
            AppButton {
                objectName: "verifyDevice"
                visible: controller.hardware_prompt
                enabled: assistant.canCheck && !controller.operation_critical
                variant: "primary"
                text: "Request verification"
                hint: "Ask the running backend to check the reconnected device."
                onClicked: controller.send_operation_input("", false)
            }
            RowLayout {
                visible: !controller.hardware_prompt
                BusyIndicator { Layout.preferredWidth: 26; Layout.preferredHeight: 26; running: visible && !theme.reducedMotion }
                Text { text: "Waiting for backend confirmation"; color: theme.accentText; Layout.fillWidth: true; wrapMode: Text.Wrap }
            }
        }
    }
}
