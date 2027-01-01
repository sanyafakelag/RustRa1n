import QtQuick
import QtQuick.Controls.impl

Item {
    id: icon
    property string name: ""
    property int size: 20
    property color color: theme.textSecondary
    implicitWidth: size
    implicitHeight: size
    IconImage {
        anchors.fill: parent
        color: icon.color
        source: icon.name.length ? "qrc:/assets/icons/" + icon.name + ".svg" : ""
        sourceSize: Qt.size(icon.size * 2, icon.size * 2)
        fillMode: Image.PreserveAspectFit
        smooth: true
        mipmap: true
    }
}
