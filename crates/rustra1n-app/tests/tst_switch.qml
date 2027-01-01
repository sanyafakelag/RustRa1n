import QtQuick
import QtTest
import "../qml" as UI
import "../qml/components" as Controls

Item {
    width: 180
    height: 100
    UI.Theme { id: theme }
    Controls.AppSwitch { id: toggle; anchors.centerIn: parent }
    TestCase {
        name: "AppSwitch"
        when: windowShown
        function init() {
            toggle.enabled = true
            toggle.checked = false
            theme.dark = false
            mouseMove(toggle, -20, -20)
        }
        function test_pointer() {
            mouseMove(toggle, 16, 20)
            tryCompare(toggle, "hovered", true)
            mousePress(toggle, 16, 20)
            compare(toggle.pressed, true)
            mouseRelease(toggle, 16, 20)
            compare(toggle.checked, true)
            tryCompare(toggle.indicator, "color", theme.accent)
            mouseClick(toggle)
            compare(toggle.checked, false)
            tryCompare(toggle.indicator, "color", theme.surfaceAlt)
        }
        function test_keyboard() {
            toggle.forceActiveFocus(Qt.TabFocusReason)
            verify(toggle.visualFocus)
            keyClick(Qt.Key_Space)
            compare(toggle.checked, true)
            theme.dark = true
            tryCompare(toggle.indicator, "color", theme.accent)
            keyClick(Qt.Key_Space)
            compare(toggle.checked, false)
        }
        function test_disabled() {
            for (const checked of [false, true]) {
                toggle.checked = checked
                toggle.enabled = false
                mouseClick(toggle)
                compare(toggle.checked, checked)
                tryCompare(toggle.indicator, "color", checked ? theme.borderStrong : theme.surfaceAlt)
            }
        }
    }
}
