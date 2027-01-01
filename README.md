<h1 align="center">
  <a href="github/docs/assets/logo.svg"><img src="github/docs/assets/banner.png" width="100%" alt="RustRa1n"></a>
</h1>

<p align="center"><strong>A better way to downgrade.</strong></p>
<p align="center">A modern, Rust-powered graphical frontend for surrealra1n. Built for simplicity, designed for control.</p>

<p align="center">
  <a href="github/CHANGELOG.md"><img src="github/docs/assets/version.svg" alt="Version 0.4.2"></a>
  <a href="Cargo.toml"><img src="github/docs/assets/language.svg" alt="Language Rust"></a>
  <a href="#installation"><img src="github/docs/assets/platform.svg" alt="Platform Linux"></a>
  <a href="LICENSE"><img src="github/docs/assets/license.svg" alt="License Apache-2.0"></a>
</p>

<p align="center">
  <a href="#installation">Installation</a> ·
  <a href="#supported-devices">Supported devices</a> ·
  <a href="github/docs/usage.md">User guide</a> ·
  <a href="github/CHANGELOG.md">Changelog</a> ·
  <a href="github/CONTRIBUTING.md">Contributing</a>
</p>

## Overview

RustRa1n brings device identification, firmware checks and guided sessions into one Linux desktop application. The interface uses Rust, Qt 6 / QML and CXX-Qt 0.10. The original [surrealra1n](https://github.com/pwnerblu/surrealra1n) runs separately in a pseudo-terminal and performs the device operations.

> [!WARNING]
> Restoring or downgrading can erase your data. Make a verified backup before proceeding. A tethered installation may require a computer to boot again.
> You need to download [surrealra1n](https://github.com/pwnerblu/surrealra1n) by yourself

## Features

- **Device overview** — inspect the detected model, USB mode, firmware and available identifiers alongside a local device image.
- **Firmware checks** — inspect IPSW manifests, compare builds and optionally query IPSW.me for signing status.
- **Guided sessions** — choose boot files, review downgrade inputs and answer recognized backend prompts with graphical controls.
- **Recovery and DFU assistance** — request Recovery with confirmation and follow model-specific button instructions. USB detection confirms the mode.
- **Progress and diagnostics** — follow observed stages and elapsed time, then open Advanced Logs for unrecognized prompts, searchable logs and technical details.
- **Desktop appearance** — switch between light and dark themes and choose an accent color.

## Screenshots

| Device overview | Tethered downgrade |
| --- | --- |
| ![Device overview](github/docs/screenshots/overview.png) | ![Tethered downgrade](github/docs/screenshots/downgrade.png) |

| IPSW manager | Tethered boot |
| --- | --- |
| ![IPSW manager](github/docs/screenshots/ipsw.png) | ![Tethered boot](github/docs/screenshots/boot.png) |

| Restore | USB diagnostics |
| --- | --- |
| ![Restore](github/docs/screenshots/restore.png) | ![USB diagnostics](github/docs/screenshots/diagnostics.png) |

| Console | Settings |
| --- | --- |
| ![Console](github/docs/screenshots/console.png) | ![Settings](github/docs/screenshots/settings.png) |

| Welcome screen | SSH ramdisk (macOS-only backend operation) |
| --- | --- |
| ![Welcome screen](github/docs/screenshots/welcome.png) | ![SSH ramdisk (macOS-only backend operation)](github/docs/screenshots/ramdisk.png) |

## Installation

1. Download the source from GitHub or clone this repository. Follow [Building from Source](#building-from-source) to produce the Linux executable.
2. Obtain [surrealra1n](https://github.com/pwnerblu/surrealra1n) separately. Review its requirements and use a trusted checkout containing an executable `surrealra1n.sh`.
3. Run `./target/release/rustra1n` as a regular desktop user. Open **Settings**, choose the backend directory and review the dependency checks. The default directory is `$HOME/surrealra1n`.

For a Linux application menu entry, run `./packaging/linux/install.sh` from the repository root after building. It copies the executable, launcher and scalable icon to `$HOME/.local`. Run it again after rebuilding to update the installed copy. Packagers can set `PREFIX=/usr` and `DESTDIR` for a staged installation.
4. Connect your device and check **Overview** before choosing an operation. See the [user guide](github/docs/usage.md) for session controls and troubleshooting.

The current Linux target is **x86-64**. Guided launch rules recognize surrealra1n `v2.3.4` and `v2.4 beta 3`. Other backend versions can leave operations unavailable.

## Supported Devices

The [device catalog](crates/rustra1n-core/src/device_catalog.rs) contains 40 ProductType identifiers across these model families.

| Family | Models in the catalog |
| --- | --- |
| iPhone | 5s, 6, 6 Plus, 8, 8 Plus, X, XS, XS Max, XR, 11, 11 Pro, 11 Pro Max, SE (2nd generation) |
| iPad | Air, Air 2, Air (3rd generation), mini 2, mini 3, mini 4, mini (5th generation), iPad (8th and 9th generations) |
| iPod touch | 6th generation |

**Recognition alone does not establish restore support.** The [preflight checks](crates/rustra1n-core/src/preflight.rs) evaluate the requested operation, device, host, backend and required files. Some combinations require additional hardware. Check the result for your exact device and firmware. A successful preflight cannot guarantee a successful restore.

## Building from Source

Use Rust 1.88 or later, a C++ toolchain, pkg-config, Qt 6 development tools and QML modules, and libusb development files. Keep the Qt tools and runtime plugins on matching versions.

<details>
<summary>Linux package examples and backend limitations</summary>

The following are starting points for a manual installation. Names and availability vary by release. Install Rust separately if the distribution toolchain is too old.

| Distribution | Build packages and common USB tools |
| --- | --- |
| Arch Linux | `sudo pacman -S --needed base-devel cmake ninja qt6-base qt6-declarative qt6-svg qt6-wayland libusb libplist libimobiledevice usbmuxd` |
| Debian, Ubuntu, Linux Mint | `sudo apt install build-essential cmake ninja-build pkg-config qt6-base-dev qt6-declarative-dev qt6-svg-dev qt6-wayland qml6-module-qtquick qml6-module-qtquick-window qml6-module-qtquick-controls qml6-module-qtquick-layouts qml6-module-qtquick-dialogs qml6-module-qtquick-templates qml6-module-qtqml-workerscript libusb-1.0-0-dev libimobiledevice-dev libimobiledevice-utils libplist-dev usbmuxd` |
| Fedora | `sudo dnf install gcc-c++ cmake ninja-build pkgconf-pkg-config qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtsvg-devel qt6-qtwayland libusb1-devel libimobiledevice-devel libplist-devel usbmuxd` |
| openSUSE | `sudo zypper install gcc-c++ cmake ninja pkg-config qt6-base-devel qt6-declarative-devel qt6-svg-devel qt6-wayland libusb-1_0-devel libimobiledevice-devel libplist-devel usbmuxd` |

Other distributions can use the equivalent Qt Quick, Controls (including Material), Dialogs, Layouts, SVG, libusb and QML runtime packages. Install the platform plugin for the desktop session, Wayland or X11/xcb. Build on the target distribution to avoid incompatible Qt and glibc binaries. To select a specific Qt installation, set `QMAKE` to its qmake executable before building.

The optional libimobiledevice / libplist FFI uses pkg-config. A CLI-only build with USB fallback is available with `cargo build -p rustra1n-app --release --no-default-features`. The system `irecovery` tool from libirecovery is optional. Git, Bash, curl, jq, bc and other backend dependencies are listed under **Settings**. The checker reads `ID` and `ID_LIKE` in `/etc/os-release`, checks executable paths and distinguishes development packages from runtime tools.

The GUI never executes its installation hints. **The upstream script can request sudo, install packages and update its own files.** Review the confirmation before opening a session. The installed v2.3.4 script treats zypper as a Fedora-like environment and may invoke dnf. RustRa1n blocks an unverified zypper-only launch. Distribution detection and installation hints do not imply upstream support. The platform abstraction includes macOS for future porting.

</details>

From the workspace root, run

```bash
cargo build --release --locked
./target/release/rustra1n
```

### Verification

See [contributor checks](github/CONTRIBUTING.md#verification) for the automated tests and optional desktop checks. Previous development checks used Arch Linux x86-64 and Qt 6.12.1. The offscreen suite uses mock device commands and an isolated PTY. Wayland and usbmuxd access were restricted in the test environment. Physical restores, other distributions and macOS remain unverified.

## Roadmap

Proposed priorities for future work

- Document reproducible desktop checks on Wayland and X11 across Linux distributions.
- Expand isolated tests for backend prompt variations and USB reconnection.
- Publish privacy-reviewed screenshots and record verified device and firmware combinations.

## Credits

етот софтваре являеться оберткой surrealra1n и не как не связан с апле

- [sanyafakelag](https://github.com/sanyafakelag) — Creator & Developer
- [pwnerblu](https://github.com/pwnerblu) — Original surrealra1n Developer.
- [surrealra1n contributors](https://github.com/pwnerblu/surrealra1n/graphs/contributors) — Upstream Development & Research.
- [sqmrak](https://github.com/sqmrak) — UI Inspiration ([rust-ios-kit](https://github.com/sqmrak/rust-ios-kit)).

### Upstream acknowledgements

The [surrealra1n README](https://github.com/pwnerblu/surrealra1n#thanks-to) and `surrealra1n.sh` credit the following people and projects.

- [libimobiledevice team](https://github.com/libimobiledevice), [tihmstar](https://github.com/tihmstar), [LukeeGD/LukeZGD](https://github.com/LukeZGD), [xerub](https://github.com/xerub) and [plooshi](https://github.com/plooshi) — tools downloaded by surrealra1n.
- [Mineek](https://github.com/Mineek) — iPhone X restored patcher, openra1n and seprmvr64.
- [Nathan (verygenericname)](https://github.com/verygenericname) — [SSHRD_Script](https://github.com/verygenericname/SSHRD_Script).
- [kok3shidoll](https://github.com/kok3shidoll) — [daibutsu](https://github.com/kok3shidoll/daibutsu).
- [Clarity](https://github.com/TheRealClarity) — [daibutsu fork](https://github.com/TheRealClarity/daibutsu) and [wtfis](https://github.com/TheRealClarity/wtfis).
- [iSuns9](https://github.com/iSuns9) — [asr64_patcher fork](https://github.com/iSuns9/asr64_patcher).
- [bodyc1m](https://github.com/bodyc1m) — iPod touch 6 support and Arch Linux/Fedora port.

### Open Source Licenses

- [Apache License 2.0](LICENSE) — RustRa1n, separately distributed surrealra1n (© 2025 pwnerblu) and Google’s [Material Symbols Rounded](https://github.com/google/material-design-icons).
- [MIT](crates/rustra1n-app/assets/devices/ATTRIBUTION.md) — device frames adapted from [pixelsign/html5-device-mockups](https://github.com/pixelsign/html5-device-mockups), © 2017 Angelos Arnis, Tomi Hiltunen. The attribution file includes the license, original design credits and modifications.
- MIT — plist, portable-pty, rusb and zip.
- MIT or Apache-2.0 — [CXX-Qt](https://github.com/KDAB/cxx-qt) including cxx-qt-build and cxx-qt-lib, cxx, anyhow, chrono, directories, libc, pkg-config, regex, serde, serde_json, sha1 and sha2.
- See the respective projects for [Qt 6 / QML licensing](https://www.qt.io/licensing/), [libusb](https://github.com/libusb/libusb), [libimobiledevice](https://github.com/libimobiledevice/libimobiledevice) and [libirecovery](https://github.com/libimobiledevice/libirecovery).

See also [NOTICE](NOTICE) and [release notes](github/CHANGELOG.md).

## Disclaimer

RustRa1n is an independent project with no affiliation with Apple. The upstream backend is maintained separately and can request elevated privileges, install packages or update its own files. Review each prompt and keep the GUI unprivileged. Never interrupt a restore or disconnect a device during a critical operation.

Logs and screenshots may expose identifiers, paths and other private information. Review and redact them before sharing. A normal backend exit alone does not confirm the result on your device.


## Shitpost
самрак привет го калаба я твой фантан
