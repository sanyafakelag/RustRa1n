mod bridge;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString, QUrl};

fn main() {
    std::process::exit(run("qrc:/qt/qml/org/rustra1n/ui/qml/Main.qml"));
}

pub fn run(url: &str) -> i32 {
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("Run RustRa1n as a regular desktop user.");
        std::process::exit(1);
    }
    // Enable clean cross-platform styling so custom QML theme renders crisply
    QQuickStyle::set_style(&QString::from("Basic"));

    let mut app = QGuiApplication::new();
    if let Some(mut app_pin) = app.as_mut() {
        app_pin
            .as_mut()
            .set_application_name(&QString::from("RustRa1n"));
        app_pin
            .as_mut()
            .set_application_display_name(&QString::from("RustRa1n"));
        app_pin
            .as_mut()
            .set_application_version(&QString::from(env!("CARGO_PKG_VERSION")));
        app_pin
            .as_mut()
            .set_organization_name(&QString::from("RustRa1n"));
        app_pin
            .as_mut()
            .set_organization_domain(&QString::from("org.rustra1n"));
    }

    QGuiApplication::set_desktop_file_name(&QString::from("org.rustra1n.RustRa1n"));
    if !bridge::qobject::apply_application_icon() {
        eprintln!("RustRa1n could not load its embedded window icon.");
    }

    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine_pin) = engine.as_mut() {
        let _failure = engine_pin.as_mut().on_object_creation_failed(|_, _| {
            eprintln!("RustRa1n could not create the QML window.");
            std::process::exit(1);
        });
        engine_pin.load(&QUrl::from(url));
    }
    app.as_mut().map(|app| app.exec()).unwrap_or(1)
}
