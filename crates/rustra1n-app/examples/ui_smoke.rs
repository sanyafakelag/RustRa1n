//! Exercise the real compiled QML module from a GUI main thread.
#[path = "../src/main.rs"]
#[allow(dead_code)]
mod application;

fn main() {
    assert_eq!(std::env::var("RUSTRA1N_TEST_SANDBOX").as_deref(), Ok("1"));
    std::process::exit(application::run(concat!(
        "file://",
        env!("CARGO_MANIFEST_DIR"),
        "/tests/smoke.qml"
    )));
}
