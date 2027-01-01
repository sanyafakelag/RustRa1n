import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Material.impl
import QtQuick.Layouts
import org.rustra1n.ui 1.0

Item {
    id: rail
    property string currentPage
    property bool operationActive
    signal navigate(string pageId)
    implicitWidth: 100
    readonly property bool dense: height < 620
    ColumnLayout {
        anchors.fill: parent
        anchors.bottomMargin: 8
        spacing: 1
        Repeater {
            model: [["overview", "Overview", "overview"], ["ipsw", "IPSW", "ipsw"], ["downgrade", "Downgrade", "downgrade"], ["boot", "Boot", "boot"], ["restore", "Restore", "restore"], ["sshrd", "Ramdisk", "sshrd"], ["operation", appWindow.guidedKey ? "Progress" : "Advanced Logs", "activity"], ["tools", "Tools", "tools"], ["settings", "Settings", "settings"]]
            AbstractButton {
                id: tab
                required property var modelData
                required property int index
                readonly property bool selected: rail.currentPage === modelData[0]
                text: modelData[1]
                Layout.fillWidth: true
                Layout.preferredHeight: Math.min(74, (rail.height - 18) / 9)
                Layout.fillHeight: index === 8
                hoverEnabled: true
                onClicked: rail.navigate(modelData[0])
                ToolTip.visible: hovered && rail.dense
                ToolTip.text: text
                Accessible.role: Accessible.PageTab
                Accessible.selected: selected
                contentItem: Item {
                    Column {
                        anchors.horizontalCenter: parent.horizontalCenter
                        y: tab.index === 8 ? parent.height - height - 4 : (parent.height - height) / 2
                        spacing: 4
                        Rectangle {
                            anchors.horizontalCenter: parent.horizontalCenter
                            width: tab.selected || tab.hovered ? 60 : 38
                            height: 34
                            radius: 17
                            color: tab.selected ? theme.accentSoft : "transparent"
                            border.width: tab.visualFocus ? 2 : 0
                            border.color: theme.accent
                            Behavior on width {
                                NumberAnimation {
                                    duration: theme.motion(220)
                                    easing.type: Easing.OutCubic
                                }
                            }
                            Behavior on color {
                                ColorAnimation {
                                    duration: theme.motion(170)
                                }
                            }
                            Ripple {
                                visible: !theme.reducedMotion
                                anchors.fill: parent
                                clip: true
                                clipRadius: parent.radius
                                pressed: tab.pressed
                                active: tab.hovered || tab.down
                                color: Qt.alpha(theme.textPrimary, 0.1)
                            }
                            SvgIcon {
                                anchors.centerIn: parent
                                size: 23
                                name: tab.modelData[2]
                                color: tab.selected ? theme.accentText : theme.textSecondary
                            }
                            Rectangle {
                                visible: tab.index === 6 && rail.operationActive
                                x: parent.width / 2 + 11
                                y: 3
                                width: 9
                                height: width
                                radius: width / 2
                                color: theme.success
                            }
                        }
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: tab.text
                            visible: !rail.dense
                            color: tab.selected ? theme.accent : theme.textSecondary
                            font.pixelSize: tab.index === 6 && !appWindow.guidedKey ? 11 : 12
                            font.weight: tab.selected ? Font.Bold : Font.Medium
                        }
                    }
                }
            }
        }
    }
}
