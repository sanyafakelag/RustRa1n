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
    width: Math.min(526, parent.width - 56)
    padding: theme.dialogPadding
    property bool bootReview: false
    closePolicy: Popup.CloseOnEscape
    onAboutToShow: {
        consent.checked = false;
        typed.clear();
    }
    onOpened: cancel.forceActiveFocus()
    Overlay.modal: Rectangle {
        color: theme.overlayBg
    }
    enter: Transition {
        NumberAnimation {
            property: "opacity"
            from: 0
            to: 1
            duration: theme.controlTime
        }
        NumberAnimation {
            property: "scale"
            from: 0.95
            to: 1
            duration: theme.motion(200)
            easing.type: Easing.OutCubic
        }
    }
    background: Rectangle {
        color: theme.surface
        radius: theme.dialogRadius
    }
    contentItem: ColumnLayout {
        spacing: theme.dialogSpacing
        RowLayout {
            Layout.fillWidth: true
            spacing: 14
            Rectangle {
                implicitWidth: 44
                implicitHeight: 44
                radius: 22
                color: dialog.bootReview ? theme.warningSoft : theme.dangerSoft
                SvgIcon {
                    anchors.centerIn: parent
                    name: dialog.force ? "lock" : "alert"
                    size: 24
                    color: dialog.bootReview ? theme.warning : theme.danger
                }
            }
            Text {
                text: dialog.title
                color: theme.textPrimary
                font.pixelSize: 23
                font.weight: Font.DemiBold
                Layout.fillWidth: true
                wrapMode: Text.Wrap
            }
        }
        Flickable {
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(messageText.implicitHeight, Math.max(100, appWindow.height - 350))
            clip: true
            activeFocusOnTab: contentHeight > height
            Keys.onUpPressed: contentY = Math.max(0, contentY - 36)
            Keys.onDownPressed: contentY = Math.min(contentHeight - height, contentY + 36)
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
            objectName: "trustBackend"
            visible: dialog.launching
            Layout.fillWidth: true
            text: "I trust this backend and allow it to request sudo and install missing system packages."
            padding: 14
            hoverEnabled: true
            focusPolicy: Qt.StrongFocus
            background: Rectangle {
                radius: theme.radiusMd
                color: consent.down ? theme.surfacePressed : consent.hovered ? theme.surfaceHover : theme.surfaceAlt
                border.width: consent.visualFocus ? 2 : 0
                border.color: theme.accent
                Behavior on color { ColorAnimation { duration: theme.controlTime } }
            }
            indicator: Rectangle {
                width: 21; height: 21; radius: 5
                x: consent.leftPadding; y: (consent.height - height) / 2
                border.width: 2
                border.color: consent.checked || consent.hovered ? theme.accent : theme.textMuted
                color: consent.checked ? theme.accent : theme.surface
                Behavior on color { ColorAnimation { duration: theme.controlTime } }
                SvgIcon {
                    visible: consent.checked
                    name: "check"
                    color: theme.primaryForeground
                    anchors.centerIn: parent
                    size: 17
                }
            }
            contentItem: Text {
                leftPadding: consent.indicator.width + 12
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
                objectName: "acceptConfirmation"
                text: dialog.confirmLabel
                variant: dialog.bootReview ? "primary" : "danger"
                enabled: (!dialog.launching || consent.checked) && (!dialog.force || typed.text === "STOP")
                onClicked: {
                    dialog.close();
                    dialog.confirmed();
                }
            }
        }
    }
}
