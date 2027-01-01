import QtQuick

// Some legacy PNGs contain only the front glass. Fill their transparent
// margins with a matching case, leaving the original glass visible.
Item {
    id: bezel
    required property string imageKey
    readonly property bool tablet: imageKey.startsWith("ipad")
    readonly property bool touch: imageKey.startsWith("ipod")
    readonly property bool small: touch || imageKey.startsWith("iphone5s")
    readonly property bool light: /_(white|silver|gold)$/.test(imageKey)
    readonly property color metal: imageKey.endsWith("_gold") ? "#ccb18d" : light ? "#b6b9bf" : "#696b70"
    readonly property color face: light ? "#f5f4f1" : "#131416"
    visible: /^(iphone5s|iphone6plus|iphone6|iphone8plus|ipad_classic|ipadair2|ipodtouch6)_/.test(imageKey)
    Rectangle {
        anchors.fill: parent
        anchors.margins: bezel.width * 0.006
        radius: width * (bezel.tablet ? 0.05 : bezel.small ? 0.124 : 0.143)
        color: bezel.face
        border.width: Math.max(1, bezel.width * (bezel.tablet ? 0.007 : 0.015))
        border.color: bezel.metal
        Rectangle {
            visible: !bezel.tablet && !bezel.touch
            anchors.horizontalCenter: parent.horizontalCenter
            y: parent.height * (bezel.small ? 0.079 : 0.064)
            width: parent.width * 0.165
            height: width * 0.1
            color: "#33343a"
            radius: height / 2
        }
        Rectangle {
            x: parent.width * (bezel.tablet || bezel.small ? 0.5 : 0.34) - width / 2
            y: parent.height * (bezel.tablet ? 0.039 : bezel.small ? 0.048 : 0.067) - width / 2
            width: parent.width * (bezel.tablet ? 0.015 : 0.03)
            height: width
            radius: width / 2
            border.width: 1
            border.color: "#33343c"
            color: "#10213a"
        }
        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            y: parent.height * (bezel.tablet ? 0.959 : bezel.small ? 0.932 : 0.943) - width / 2
            width: parent.width * (bezel.tablet ? 0.069 : bezel.small ? 0.175 : 0.146)
            height: width
            radius: width / 2
            border.width: Math.max(1, width * 0.057)
            border.color: bezel.touch ? "#48494b" : bezel.metal
            color: bezel.face
            Rectangle {
                visible: bezel.touch || bezel.imageKey.startsWith("ipad_classic")
                anchors.centerIn: parent
                width: parent.width * 0.42
                height: width
                color: "transparent"
                border.color: "#98999c"
                radius: 3
            }
        }
        Repeater {
            model: 2
            Rectangle {
                required property int index
                x: bezel.tablet ? parent.width : -width
                y: parent.height * (0.181 + index * 0.073)
                width: bezel.width * 0.006
                height: parent.height * 0.052
                radius: width / 2
                color: bezel.metal
            }
        }
    }
}
