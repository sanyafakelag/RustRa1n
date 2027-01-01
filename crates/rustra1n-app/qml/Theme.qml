import QtQuick

QtObject {
    id: theme
    // Older Qt releases do not expose the desktop motion preference.
    readonly property var accessibilityHints: Qt.application.styleHints?.accessibility
    readonly property bool reducedMotion: accessibilityHints?.motionPreference === 1
    readonly property int controlTime: reducedMotion ? 0 : 160
    function motion(ms) { return reducedMotion ? 0 : ms }
    property bool dark: true
    property string key: "indigo"
    // Primary, primary container and low-tonal surface pairs.
    readonly property var palettes: ({
        indigo:  ["#5155a4","#bfc2ff","#e1e1ff","#363970","#f1f0fa","#191922"],
        blue:    ["#135eac","#a5c9ff","#d5e5ff","#213f67","#edf3fb","#141b25"],
        teal:    ["#006a68","#7ed8d2","#b2efea","#144e4b","#eaf5f3","#131f20"],
        emerald: ["#176b48","#8adaaf","#bef2d2","#1d523b","#ecf5ee","#141e19"],
        amber:   ["#85520a","#ffbd69","#ffdfb6","#5b3e1a","#faf2e9","#241c15"],
        rose:    ["#9a3e61","#ffb0ca","#ffd9e4","#653048","#fdf0f4","#241922"],
        slate:   ["#465e73","#b6cde5","#d9e7f6","#31485e","#eff3f7","#181d22"]
    })
    readonly property var palette: palettes[key] || palettes.indigo
    readonly property color windowBg: palette[dark ? 5 : 4]
    readonly property color sidebarBg: windowBg
    readonly property color surface: Qt.tint(windowBg, dark ? "#12ffffff" : "#caffffff")
    readonly property color surfaceAlt: Qt.tint(windowBg, dark ? "#20ffffff" : "#0a241e37")
    readonly property color surfaceHover: Qt.tint(surface, dark ? "#16ffffff" : "#100a0928")
    readonly property color surfacePressed: Qt.tint(surface, dark ? "#2cffffff" : "#1d0a0928")
    readonly property color terminalBg: "#14151e"
    readonly property color terminalText: "#e1e4f0"
    readonly property color overlayBg: "#820b0b17"
    readonly property color border: dark ? "#41414e" : "#dcdce7"
    readonly property color borderStrong: dark ? "#838392" : "#898998"
    readonly property color textPrimary: dark ? "#f5f4fb" : "#1c1c26"
    readonly property color textSecondary: dark ? "#d2d1df" : "#41414f"
    readonly property color textMuted: dark ? "#bbbaca" : "#565666"
    readonly property color accent: palette[dark ? 1 : 0]
    readonly property color primaryForeground: dark ? "#16162a" : "#ffffff"
    readonly property color accentSoft: palette[dark ? 3 : 2]
    readonly property color accentText: dark ? palette[2] : Qt.darker(accent,1.22)
    readonly property color success: dark ? "#91e0bc" : "#146448"
    readonly property color successSoft: dark ? "#1a4437" : "#d7f5e6"
    readonly property color warning: dark ? "#ffcc86" : "#784506"
    readonly property color warningSoft: dark ? "#4c341e" : "#ffead0"
    readonly property color danger: dark ? "#ffb4ab" : "#a82524"
    readonly property color dangerSoft: dark ? "#602725" : "#ffdad6"
    readonly property int dialogPadding: 24
    readonly property int dialogRadius: 24
    readonly property int dialogSpacing: 16
    readonly property int radiusSm: 6
    readonly property int radiusMd: 10
    readonly property int radiusLg: 16
    readonly property string fontSans: Qt.application.font.family
    readonly property string fontMono: "monospace"
}
