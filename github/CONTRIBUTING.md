# Contributing to RustRa1n

Contributions to documentation, accessibility, device identification and reproducible tests are welcome. Search existing issues first. For a substantial change, describe the user problem and proposed scope before opening a large pull request.

## Reporting problems

Use [Bug Report](.github/ISSUE_TEMPLATE/bug_report.md) for a reproducible problem or [Feature Request](.github/ISSUE_TEMPLATE/feature_request.md) for a proposed change. Include the RustRa1n and backend versions when relevant. Identify the last visible stage and whether the problem appeared in the GUI or the upstream script.

GitHub issues are public. Remove personal identifiers, device names, ECIDs, UDIDs, nonces, credentials, private paths and serial numbers. Share only the smallest relevant redacted excerpt. Never attach raw PTY files, firmware, tickets or backups.

## Preparing a change

1. Fork the repository and create a focused branch from the default branch.
2. Follow the [build instructions](README.md#building-from-source). Keep the original surrealra1n backend separate from the frontend.
3. Reuse existing QML components and theme colors. Preserve prompt validation, explicit consent and critical-stage protections.
4. Add a regression test where practical. Update user-facing documentation and the [changelog](CHANGELOG.md) for visible changes.
5. Review the diff for generated files and sensitive data. Open a pull request describing the change, checks performed and remaining limitations.

For documentation-only changes, preview GitHub Markdown, check relative links and render any changed SVGs. No application build is needed. Keep the version badge and its alt text aligned with the workspace version at release time. Follow the [screenshot guidelines](docs/screenshots/README.md) for real captures.

## Verification

For code changes, run the relevant checks from the workspace root.

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo build --release --locked
bash crates/rustra1n-app/tests/ui-smoke.sh
```

The smoke script uses Bash, Python 3, GNU timeout, cached Cargo dependencies and Qt's offscreen plugin. It prints a temporary directory containing test captures and logs. Use isolated mocks for device operations. Never run a real restore to demonstrate a fix.

To compare both themes at three desktop scales, run the following from the workspace root. Each pass toggles the header and Settings switches and verifies the saved theme. The switch interaction test uses Qt Quick Test.

```bash
for scale in 1 1.25 1.5; do
    for theme in dark light; do
        QT_SCALE_FACTOR="$scale" RUSTRA1N_TEST_THEME="$theme" bash crates/rustra1n-app/tests/ui-smoke.sh || exit 1
    done
    QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_SCALE_FACTOR="$scale" \
        "$(qmake6 -query QT_INSTALL_BINS)/qmltestrunner" -input crates/rustra1n-app/tests/tst_switch.qml || exit 1
done
```

For desktop changes, launch the release binary with the appropriate Qt plugin. Run each command separately and close the application before the next check.

```bash
QT_QPA_PLATFORM=offscreen ./target/release/rustra1n
QT_QPA_PLATFORM=wayland ./target/release/rustra1n
QT_QPA_PLATFORM=xcb ./target/release/rustra1n
```

Offscreen mode stays in the event loop until stopped. Wayland and X11 require a matching desktop session. Record which checks ran and any environmental limits.

The optional read-only USB probe requires host access and is excluded from normal tests.

```bash
cargo test -p rustra1n-core --test backend_integration usb_visibility_probe -- --ignored --nocapture
```

## Attribution

Preserve [LICENSE](../LICENSE), [NOTICE](../NOTICE) and existing asset credits. Include the source, license and modifications for any new third-party material.
