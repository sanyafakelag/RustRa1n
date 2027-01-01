use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let qml_files = [
        "qml/Theme.qml",
        "qml/Main.qml",
        "qml/components/SvgIcon.qml",
        "qml/components/AppSwitch.qml",
        "qml/components/DevicePortrait.qml",
        "qml/components/SectionCard.qml",
        "qml/components/StatusBadge.qml",
        "qml/components/InfoRow.qml",
        "qml/components/AppButton.qml",
        "qml/components/Sidebar.qml",
        "qml/components/FileDropZone.qml",
        "qml/components/TerminalView.qml",
        "qml/components/DfuGuideModal.qml",
        "qml/components/PwnedDfuAssistant.qml",
        "qml/components/PromptDialog.qml",
        "qml/components/ConfirmDestructiveDialog.qml",
        "qml/pages/OverviewPage.qml",
        "qml/pages/DowngradePage.qml",
        "qml/pages/BootPage.qml",
        "qml/pages/GuidedPage.qml",
        "qml/pages/RestorePage.qml",
        "qml/pages/SshrdPage.qml",
        "qml/pages/IpswPage.qml",
        "qml/pages/OperationPage.qml",
        "qml/pages/ToolsPage.qml",
        "qml/pages/SettingsPage.qml",
    ];

    println!("cargo:rerun-if-changed=assets/resources.qrc");
    println!("cargo:rerun-if-changed=assets/devices");
    println!("cargo:rerun-if-changed=assets/icons");
    println!("cargo:rerun-if-changed=../../github/docs/assets/logo.svg");
    println!("cargo:rerun-if-changed=src/application_icon.h");
    for f in &qml_files {
        println!("cargo:rerun-if-changed={f}");
    }

    CxxQtBuilder::new_qml_module(
        QmlModule::new("org.rustra1n.ui")
            .version(1, 0)
            .qml_files(qml_files),
    )
    .qt_module("Gui")
    .qt_module("Qml")
    .qt_module("QuickControls2")
    .qt_module("Svg")
    .qrc("assets/resources.qrc")
    .include_dir("src")
    .file("src/bridge.rs")
    .build();
}
