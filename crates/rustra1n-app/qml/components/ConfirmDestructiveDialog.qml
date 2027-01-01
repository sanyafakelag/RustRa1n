import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import org.rustra1n.ui 1.0

Popup {
    id: dialog
    property string title
    property string message
    property string confirmLabel
    property bool launching
    property bool force
    signal confirmed
    modal: true
    focus: true
    anchors.centerIn: parent
    width: Math.min(500, parent.width - 56)
    padding: 26
    closePolicy: Popup.CloseOnEscape
    onOpened: {
        consent.checked = false;
        typed.clear();
        cancel.forceActiveFocus();
    }
    Overlay.modal: Rectangle {
        color: theme.overlayBg
    }
    enter: Transition {
        NumberAnimation {
            property: "opacity"
            from: 0
            to: 1
            duration: 160
        }
        NumberAnimation {
            property: "scale"
            from: 0.95
            to: 1
            duration: 200
            easing.type: Easing.OutCubic
        }
    }
    background: Rectangle {
        color: theme.surface
        radius: 24
    }
    contentItem: ColumnLayout {
        spacing: 16
        SvgIcon {
            name: dialog.force ? "lock" : "alert"
            size: 26
            color: theme.danger
        }
        Text {
            text: dialog.title
            color: theme.textPrimary
            font.pixelSize: 23
            font.weight: Font.DemiBold
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
        }
        Flickable {
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(messageText.implicitHeight, Math.max(100, appWindow.height - 350))
            clip: true
            contentWidth: width
            contentHeight: messageText.implicitHeight
            ScrollBar.vertical: ScrollBar {}
            Text {
                id: messageText
                width: parent.width - 12
                text: dialog.message
                textFormat: Text.PlainText
                color: theme.textSecondary
                font.pixelSize: 14
                wrapMode: Text.Wrap
                lineHeight: 1.2
            }
        }
        CheckBox {
            id: consent
            visible: dialog.launching
            Layout.fillWidth: true
            text: "I trust this backend and allow it to request sudo and install missing system packages."
            contentItem: Text {
                leftPadding: consent.indicator.width + 10
                text: consent.text
                color: theme.textPrimary
                font.pixelSize: 14
                wrapMode: Text.WordWrap
            }
        }
        TextField {
            id: typed
            visible: dialog.force
            Layout.fillWidth: true
            placeholderText: "Type STOP to force termination"
        }
        RowLayout {
            Layout.fillWidth: true
            Item {
                Layout.fillWidth: true
            }
            AppButton {
                id: cancel
                text: "Go back"
                variant: "ghost"
                onClicked: dialog.close()
            }
            AppButton {
                text: dialog.confirmLabel
                variant: "danger"
                enabled: (!dialog.launching || consent.checked) && (!dialog.force || typed.text === "STOP")
                onClicked: {
                    dialog.close();
                    dialog.confirmed();
                }
            }
        }
    }
}
