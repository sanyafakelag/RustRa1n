import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import org.rustra1n.ui 1.0

Popup {
    id: root
    property string deviceMode: "Disconnected"
    modal: true
    focus: true
    padding: 22
    anchors.centerIn: parent
    width: Math.min(700, parent.width - 40)
    Overlay.modal: Rectangle {
        color: theme.overlayBg
    }
    enter: Transition {
        NumberAnimation {
            property: "opacity"
            from: 0
            to: 1
            duration: 150
        }
        NumberAnimation {
            property: "scale"
            from: 0.96
            to: 1
            duration: 180
            easing.type: Easing.OutCubic
        }
    }
    background: Rectangle {
        color: theme.surface
        radius: 24
    }

    property var phone: ({})
    readonly property string product: phone.product || ""
    readonly property bool volume: /^iPhone(10|11|12),/.test(product)
    readonly property bool home: /^(iPhone[67]|iPad(4|5|11|12)|iPod7),/.test(product)
    readonly property bool topKey: home && !product.startsWith("iPhone7,")
    readonly property string power: topKey ? "Top" : "Side"
    readonly property string secondary: volume ? "Volume Down" : "Home"
    readonly property bool paired: appWindow.matchesPhone(phone)
    readonly property bool success: paired && (deviceMode === "DFU" || deviceMode === "Pwned DFU")
    readonly property bool linked: controller.operation_active && !!appWindow.guidedKey
    readonly property string stage: controller.operation_stage
    property int step: 0
    property real remaining: 0
    property int duration: 1
    property double deadline: 0
    function phase(n) {
        step=n
        duration=[1,3,volume ? 4 : 10,volume ? 8 : 5,15,1][n]
        remaining=duration
        deadline=Date.now()+duration*1000
    }
    function sync() {
        if (!visible || !linked || success || !(home || volume)) return
        if (stage === "Get ready for DFU") phase(1)
        if (stage === "Hold both buttons") phase(2)
        if (stage === "Release power") phase(3)
    }
    onAboutToShow: {
        phone = linked ? appWindow.sessionPhone : appWindow.phone()
        phase(0)
        Qt.callLater(sync)
    }
    onStageChanged: sync()
    Connections {
        target: controller
        function onDevice_modeChanged() {
            if (root.visible && !root.linked && !root.step && !root.phone.image && controller.device_connected)
                Qt.callLater(function() { root.phone=appWindow.phone() })
        }
    }
    onLinkedChanged: if (!linked && visible && step > 0) phase(0)
    onSuccessChanged: if (success) phase(0)
    Timer {
        interval: 40; repeat: true
        running: root.visible && root.step > 0 && root.step < 5 && !root.success
        onTriggered: {
            root.remaining=Math.max(0,(root.deadline-Date.now())/1000)
            if (!root.remaining) root.phase(root.step+1)
        }
    }
    contentItem: ColumnLayout {
        spacing: 14
        Text { text: "DFU assistant"; color: theme.textPrimary; font.pixelSize: 26; font.weight: Font.DemiBold }
        RowLayout {
            Layout.fillWidth: true; spacing: 30
            Item {
                Layout.preferredHeight: Math.min(290, appWindow.height * 0.44)
                Layout.preferredWidth: 216
                LegacyBezel { anchors.centerIn: frame; width: frame.paintedWidth; height: frame.paintedHeight; imageKey: root.phone.image || "" }
                Image {
                    id: frame
                    anchors.fill: parent; fillMode: Image.PreserveAspectFit; smooth: true; mipmap: true
                    source: root.phone.image ? "qrc:/assets/devices/"+root.phone.image+".png" : ""
                }
                Item {
                    width: frame.paintedWidth; height: frame.paintedHeight; anchors.centerIn: frame
                    visible: frame.status === Image.Ready && !root.success && (root.home || root.volume)
                    Rectangle {
                        visible: root.step === 2
                        width: root.topKey ? 30 : 6; height: root.topKey ? 6 : 32
                        x: root.topKey ? parent.width*0.76 : parent.width-2
                        y: root.topKey ? -3 : parent.height*0.21
                        color: theme.accent; radius: 3; border.color: theme.surface
                    }
                    Rectangle {
                        visible: root.step === 2 || root.step === 3
                        width: root.volume ? 6 : 18; height: root.volume ? 24 : 18
                        x: root.volume ? -4 : (parent.width-width)/2
                        y: root.volume ? parent.height*0.29 : parent.height*0.945-height/2
                        color: theme.accent; border.color: theme.surface; radius: 9
                    }
                }
            }
            ColumnLayout {
                Layout.fillWidth: true; spacing: 12
                Text { text: root.phone.name || ""; color: theme.textSecondary; font.pixelSize: 15 }
                Item {
                    Layout.preferredWidth: 94; Layout.preferredHeight: 94
                    visible: !root.success && root.step > 0 && root.step < 5
                    Canvas {
                        id: dial
                        anchors.fill: parent
                        property real fraction: root.remaining/root.duration
                        onFractionChanged: requestPaint()
                        onPaint: {
                            const ctx=getContext("2d")
                            ctx.clearRect(0,0,width,height)
                            ctx.lineWidth=6
                            ctx.lineCap="round"
                            ctx.strokeStyle=theme.accentSoft
                            ctx.beginPath(); ctx.arc(47,47,42,0,Math.PI*2); ctx.stroke()
                            ctx.strokeStyle=theme.accent
                            ctx.beginPath(); ctx.arc(47,47,42,-Math.PI/2,Math.PI*(2*fraction-0.5)); ctx.stroke()
                        }
                    }
                    Text { anchors.centerIn: parent; text: Math.ceil(root.remaining); font.pixelSize: 38; color: theme.accentText }
                }
                Text {
                    Layout.fillWidth: true; wrapMode: Text.Wrap
                    color: root.success ? theme.success : theme.textPrimary; font.pixelSize: 19; font.weight: Font.DemiBold
                    text: root.success ? "DFU mode detected" : !root.home && !root.volume ? "Connect a supported device to see button instructions."
                        : root.step === 1 ? "Get ready"
                        : root.step === 2 ? "Hold " + root.power + " and " + root.secondary + " together"
                        : root.step === 3 ? "Release " + root.power + ". Keep holding " + root.secondary + "."
                        : root.step === 4 ? "Release both buttons. Checking USB…"
                        : root.step === 5 ? "DFU not confirmed. Check USB and try again."
                        : root.volume ? "Start from Recovery mode. Locate Side and Volume Down." : "Locate the " + root.power + " and Home buttons."
                }
                Text {
                    Layout.fillWidth: true; wrapMode: Text.Wrap; color: theme.textSecondary
                    text: root.success ? "You can release the buttons." : "Keep USB connected. Only detection of this device confirms DFU."
                }
            }
        }
        Text {
            visible: /^(iPhone1[12]|iPad1[12]),/.test(root.product)
            Layout.fillWidth: true; wrapMode: Text.Wrap; color: theme.warning
            text: "A12/A13 requires separate Raspberry Pi Pico hardware for the backend’s Pwned DFU step. Standard DFU does not confirm that step."
        }
        RowLayout {
            Text { text: root.deviceMode; color: theme.textSecondary; Layout.fillWidth: true }
            AppButton { text: root.success ? "Done" : "Cancel"; onClicked: root.close() }
            AppButton {
                objectName: "dfuStart"
                visible: !root.success && (root.home || root.volume) && (root.step === 0 || root.step === 5)
                enabled: root.paired && (!root.volume || root.deviceMode === "Recovery") && !controller.operation_critical
                text: root.step === 5 ? "Retry" : "Start"; variant: "primary"
                onClicked: root.phase(1)
            }
        }
    }
}
