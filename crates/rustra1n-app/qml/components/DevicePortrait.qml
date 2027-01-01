import QtQuick
import org.rustra1n.ui 1.0

Item {
    id: portrait
    required property string imageKey
    property string imageName: ""
    property bool showFallback: true
    readonly property real paintedWidth: frame.paintedWidth
    readonly property real paintedHeight: frame.paintedHeight
    readonly property bool ready: frame.status === Image.Ready
    // Use the same inner margin and relative device sizes on every page.
    readonly property real inset: Math.min(12, Math.round(Math.min(width, height) * 0.035))
    readonly property real extent: imageKey.startsWith("ipod") ? 0.77
        : imageKey.startsWith("iphone5s") ? 0.82
        : imageKey.startsWith("ipadmini") ? 0.88
        : /^iphone(6|8|se2|x|xs|11pro)_/.test(imageKey) ? 0.92 : 1
    // Only the original transparent mockups need a glass layer behind the frame.
    Rectangle {
        visible: portrait.ready && /^(iphone(x|xr|11|11pro|11promax)|ipadgen[89])_/.test(portrait.imageKey)
        anchors.centerIn: frame
        width: frame.paintedWidth * 0.95
        height: frame.paintedHeight * 0.96
        radius: width * (portrait.imageKey.startsWith("ipad") ? 0.026 : 0.125)
        gradient: Gradient {
            GradientStop { position: 0; color: "#363b48" }
            GradientStop { position: 1; color: "#10121a" }
        }
    }
    Image {
        id: frame
        objectName: portrait.imageName
        anchors.centerIn: parent
        width: Math.max(0, parent.width - 2 * portrait.inset) * portrait.extent
        height: Math.max(0, parent.height - 2 * portrait.inset) * portrait.extent
        source: /^[a-z0-9]+_[a-z]+$/.test(portrait.imageKey) ? "qrc:/assets/devices/" + portrait.imageKey + ".png" : ""
        // Bucket decode sizes so resizing does not reload the PNG for each pixel.
        readonly property real heightBound: Math.min(height, width * (portrait.imageKey.startsWith("ipad") ? 1.53 : 2.13))
        sourceSize.height: Math.min(960, Math.max(240, Math.ceil(heightBound * Screen.devicePixelRatio / 240) * 240))
        fillMode: Image.PreserveAspectFit
        mipmap: true
        smooth: true
    }
    SvgIcon {
        visible: portrait.showFallback && !portrait.ready
        anchors.centerIn: parent
        name: "devices"
        size: Math.min(78, portrait.width, portrait.height)
        color: theme.accentText
    }
}
