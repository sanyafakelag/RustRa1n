import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.rustra1n.ui 1.0

Flickable {
    id: view
    signal navigate(string pageId)
    signal openDfuGuide
    readonly property bool connected: controller.device_connected
    readonly property bool identified: connected && controller.device_product_type !== "Unavailable"
    readonly property bool wide: width > 775
    readonly property bool known: controller.device_image_key.length > 0
    readonly property bool normal: controller.device_mode === "Normal"
    readonly property bool ready: controller.device_supported && appWindow.allowed("interactive")
    contentWidth: width
    contentHeight: Math.max(height, layout.implicitHeight + 60)
    boundsBehavior: Flickable.StopAtBounds
    clip: true
    ScrollBar.vertical: ScrollBar {}
    onIdentifiedChanged: contentY = 0

    GridLayout {
        id: layout
        width: Math.min(view.width - 64, 1120)
        x: (view.width - width) / 2
        y: Math.max(26, (view.height - implicitHeight) / 2)
        columns: view.wide ? 2 : 1
        columnSpacing: 42
        rowSpacing: 22

        ColumnLayout {
            Layout.preferredWidth: view.wide ? layout.width * 0.39 : layout.width
            Layout.fillWidth: !view.wide
            Layout.alignment: Qt.AlignVCenter
            spacing: 16
            Item {
                id: visual
                Layout.fillWidth: true
                Layout.preferredHeight: view.wide ? Math.max(330, Math.min(480, view.height * 0.66)) : 220
                // A flat, scalloped Material shape behind the frame. The screen stays blank.
                Canvas {
                    id: halo
                    anchors.centerIn: parent
                    width: Math.min(parent.width, parent.height * 1.05)
                    height: width
                    property color pigment: theme.accentSoft
                    onPigmentChanged: requestPaint()
                    onPaint: {
                        const ctx = getContext("2d");
                        ctx.clearRect(0, 0, width, height);
                        ctx.fillStyle = pigment;
                        ctx.beginPath();
                        for (let i = 0; i <= 400; ++i) {
                            const a = i * Math.PI / 200;
                            const r = width * (0.457 + 0.024 * Math.cos(10 * a));
                            ctx.lineTo(width / 2 + r * Math.cos(a), height / 2 + r * Math.sin(a));
                        }
                        ctx.closePath();
                        ctx.fill();
                    }
                }
                Item {
                    anchors.centerIn: parent
                    width: parent.width * 0.94
                    height: parent.height * 0.94
                    visible: frame.status === Image.Ready
                    Rectangle {
                        visible: !legacy.visible
                        anchors.centerIn: parent
                        width: frame.paintedWidth * 0.95
                        height: frame.paintedHeight * 0.96
                        radius: width * 0.12
                        color: "#16171d"
                    }
                    LegacyBezel {
                        id: legacy
                        anchors.centerIn: parent
                        width: frame.paintedWidth
                        height: frame.paintedHeight
                        imageKey: controller.device_image_key
                    }
                    Image {
                        id: frame
                        objectName: "deviceImage"
                        anchors.fill: parent
                        source: view.known ? "qrc:/assets/devices/" + controller.device_image_key + ".png" : ""
                        fillMode: Image.PreserveAspectFit
                        mipmap: true
                        smooth: true
                        onSourceChanged: reveal.restart()
                    }
                    NumberAnimation {
                        id: reveal
                        target: parent
                        property: "opacity"
                        from: 0
                        to: 1
                        duration: 270
                    }
                }
                Item {
                    visible: frame.status !== Image.Ready
                    anchors.centerIn: parent
                    width: halo.width * 0.74
                    height: width
                    SvgIcon {
                        anchors.centerIn: parent
                        anchors.verticalCenterOffset: -parent.height * 0.05
                        name: "devices"
                        size: Math.round(parent.width * 0.73)
                        color: theme.accentText
                    }
                    Rectangle {
                        x: parent.width * 0.54
                        y: parent.height * 0.59
                        width: parent.width * 0.31
                        height: width
                        radius: width / 2
                        color: theme.accent
                        border.color: theme.accentSoft
                        border.width: 4
                        SvgIcon {
                            anchors.centerIn: parent
                            name: view.connected ? "usb" : "cable"
                            size: Math.round(parent.width * 0.56)
                            color: theme.primaryForeground
                        }
                    }
                }
            }
            RowLayout {
                Layout.alignment: Qt.AlignHCenter
                spacing: 10
                StatusBadge {
                    text: view.connected ? controller.device_mode : "Waiting for USB"
                    tone: !view.connected ? "neutral" : view.normal ? "success" : controller.device_mode === "Recovery" ? "warning" : "accent"
                    showDot: true
                }
                Text {
                    visible: view.connected
                    text: controller.device_detection_source
                    color: theme.textMuted
                    font.pixelSize: 13
                }
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignVCenter
            spacing: 14
            Text {
                text: view.identified ? "CONNECTED DEVICE" : "DEVICE OVERVIEW"
                font.pixelSize: 12
                font.weight: Font.Bold
                font.letterSpacing: 1.6
                color: theme.accent
            }
            Text {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: !view.connected ? "Connect your device" : !view.identified ? "USB device detected" : controller.device_model_name === "Unavailable" ? controller.device_product_type : controller.device_model_name
                color: theme.textPrimary
                font.pixelSize: view.wide ? 38 : 32
                font.weight: Font.DemiBold
                font.letterSpacing: -1.1
                wrapMode: Text.Wrap
            }
            Text {
                Layout.fillWidth: true
                visible: !view.identified || !!controller.device_diagnostic_message
                text: !view.connected ? "Connect an iPhone, iPad or iPod touch with a USB data cable. Unlock the device and accept the trust request if prompted." : controller.device_diagnostic_message || "Waiting for device information."
                color: theme.textSecondary
                font.pixelSize: 16
                lineHeight: 1.32
                wrapMode: Text.WordWrap
            }
            ColumnLayout {
                Layout.fillWidth: true
                visible: view.identified
                spacing: 0
                InfoRow {
                    label: "Device name"
                    value: controller.device_name
                }
                InfoRow {
                    label: "Finish"
                    visible: value !== "Unavailable"
                    value: controller.device_color
                }
                InfoRow {
                    label: "iOS version"
                    value: controller.device_ios_version
                }
                InfoRow {
                    label: "Build number"
                    value: controller.device_build_number
                    monospace: true
                }
                InfoRow {
                    label: "ProductType"
                    value: controller.device_product_type
                    monospace: true
                    copyable: true
                }
                InfoRow {
                    label: "Board ID"
                    value: controller.device_board_id
                    monospace: true
                }
                InfoRow {
                    label: "Processor"
                    value: controller.device_cpu
                }
                InfoRow {
                    label: "ECID"
                    value: controller.device_ecid
                    monospace: true
                    copyable: true
                }
                InfoRow {
                    label: "UDID"
                    value: controller.device_udid
                    monospace: true
                    copyable: true
                }
                InfoRow {
                    label: "APNonce"
                    visible: !muted
                    value: controller.device_ap_nonce
                    monospace: true
                    copyable: true
                }
            }
            RowLayout {
                visible: view.connected
                Layout.fillWidth: true
                spacing: 10
                SvgIcon {
                    name: view.ready ? "check_circle" : "info"
                    color: view.ready ? theme.success : theme.warning
                }
                Text {
                    Layout.fillWidth: true
                    text: !view.known ? "Compatibility unknown until the model is identified in the catalog." : !controller.device_supported ? controller.device_support_notes : !appWindow.allowed("interactive") ? (controller.operation_active ? controller.operation_state : appWindow.reason("interactive")) : "Model listed by surrealra1n " + controller.backend_version + ". Check firmware compatibility for each operation."
                    color: theme.textSecondary
                    font.pixelSize: 14
                    wrapMode: Text.WordWrap
                }
            }
            Flow {
                Layout.fillWidth: true
                Layout.topMargin: 8
                spacing: 9
                AppButton {
                    visible: !view.identified
                    text: "USB diagnostics"
                    iconName: "usb"
                    variant: "primary"
                    onClicked: view.navigate("tools")
                }
                AppButton {
                    visible: view.identified && controller.device_supported
                    text: "Downgrade"
                    iconName: "downgrade"
                    variant: "primary"
                    onClicked: view.navigate("downgrade")
                }
                AppButton {
                    visible: view.identified && controller.device_supported
                    text: "Restore"
                    iconName: "restore"
                    onClicked: view.navigate("restore")
                }
                AppButton {
                    visible: view.identified && controller.device_supported
                    text: "Boot"
                    iconName: "boot"
                    onClicked: view.navigate("boot")
                }
                AppButton {
                    text: "IPSW library"
                    visible: !view.identified
                    iconName: "ipsw"
                    onClicked: view.navigate("ipsw")
                }
                AppButton {
                    text: "DFU guide"
                    iconName: "info"
                    variant: "ghost"
                    onClicked: view.openDfuGuide()
                }
                AppButton {
                    visible: !controller.backend_ready
                    text: "Set up backend"
                    iconName: "settings"
                    variant: "ghost"
                    onClicked: view.navigate("settings")
                }
            }
        }
    }
}
