# Changelog

## 0.4.2 — Final Release Polish

- Embedded the RustRa1n logo in the Qt application and added a matching Linux launcher, desktop ID and install script.
- Unified theme, follow-log and legacy APFS switches. Privilege consent remains a separate checkbox.
- Standardized portrait fitting and refined compact layouts and dialog spacing.

## 0.4.1 — Final Visual Polish & Device Identity

- Added local model-specific device renders and a shared portrait for Overview, Boot and the guided screens. Visual identification grants no operation support.
- Refined Boot, SSH Ramdisk, confirmations and shared controls, with clearer keyboard focus and reduced motion.
- Kept boot, recovery, USB and backend procedures unchanged.

## 0.4.0 — Guided Tethered Boot & UX Improvements

- Added a dedicated waiting screen for Pwned DFU. The UI distinguishes a USB connection from explicit backend confirmation and handles missing confirmation and reconnection.
- Expanded the DFU button guide and Recovery prompt with step information, device identity checks and disconnect feedback.
- Added a progress view for guided sessions, with observed stages, possible boot steps, elapsed time, USB state and access to Advanced Logs.
- Separated normal process exit from confirmed boot. Verification checks the same device and selected iOS version after a DFU transition and observed boot transfer.
- Revised confirmation dialogs, branch controls, backend folder checks and in-memory log clearing.

- Added repository artwork, setup and compatibility documentation, contribution guidelines and GitHub templates.
- Documented project credits, upstream acknowledgements and third-party licenses.

## 0.3.0-alpha — Guided Experience Update

- Added guided Boot and Downgrade sessions, live menu buttons, restore confirmation and a stage history with elapsed time and reported progress.
- Added checks for boot file sets by ProductType and version, including decimal and hexadecimal ECID records.
- Added a user-confirmed Recovery request with timeout and device matching, plus a model-specific DFU guide with local images, button highlights and USB confirmation.
- Added a full PTY view and rotating raw session files alongside structured logs. Raw files can contain sensitive data.
- Replaced the legacy APFS checkbox with an animated switch. The existing setting and backend flag are unchanged.
- Extended isolated smoke tests to exercise mode transitions and reject premature continuation.

## 0.2.0-alpha — Material Design Update

### Desktop

- Added a Material 3 navigation rail, tonal surfaces, theme and accent selection, keyboard focus, ripple feedback, snackbars and modal confirmations.
- Reworked Overview with an adaptive layout, distinct model and device names, USB-only and disconnected states, and 54 local images for 40 ProductTypes. Shared front views and QML bezels cover older devices.
- Added console search, log filters, follow mode, copy and export, prompt-aware replies, stage progress and exit status.

### Reliability

- Restored the damaged PTY event branches. Output drains before exit, split UTF-8 and ANSI sequences survive read boundaries, and a user interrupt is distinguished from an unexpected nonzero exit.
- Protected active sessions from accidental window closure and guarded critical cancellation. Added checks for stale prompt replies, control characters and password echo.
- Unified guided launch checks across Rust and QML. Added validation for IPSW manifests, model/build mismatches, required ticket files, platform exclusions, boot directories and backend version. Replaced static signed firmware versions with opt-in IPSW.me checks.
- Added Linux sysfs detection, socket-aware USB diagnostics, executable discovery on PATH and package hints for Arch, Debian derivatives, Fedora and openSUSE.
- Preserved earlier settings and added atomic configuration replacement. Updated the minimum Rust version to 1.88 for the locked dependencies.
- Added isolated PTY tests and a QML smoke suite for navigation, device changes, settings, progress, filtering and export.

### Scope

The original surrealra1n script remains external. Hardware restoration and platform certification are outside the automated tests. See [verification notes](README.md#verification).
