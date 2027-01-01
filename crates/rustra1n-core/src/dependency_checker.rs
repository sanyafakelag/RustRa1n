use crate::models::DependencyItem;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostPlatform {
    ArchLinux,
    DebianLinux,
    FedoraLinux,
    SuseLinux,
    OtherLinux,
    MacOs,
    Other,
}

impl HostPlatform {
    pub fn detect() -> Self {
        if cfg!(target_os = "macos") {
            return HostPlatform::MacOs;
        }
        if cfg!(target_os = "linux") {
            if let Ok(os_release) = std::fs::read_to_string("/etc/os-release") {
                return Self::from_os_release(&os_release);
            }
            return Self::OtherLinux;
        }
        Self::Other
    }

    pub fn from_os_release(contents: &str) -> Self {
        for field in ["ID", "ID_LIKE"] {
            for line in contents.lines() {
                let Some((key, value)) = line.split_once('=') else {
                    continue;
                };
                if key.trim() != field {
                    continue;
                }
                for id in value.trim().trim_matches(['\'', '"']).split_whitespace() {
                    match id.to_ascii_lowercase().as_str() {
                        "arch" | "manjaro" => return Self::ArchLinux,
                        "debian" | "ubuntu" | "linuxmint" => return Self::DebianLinux,
                        "fedora" | "rhel" | "centos" => return Self::FedoraLinux,
                        "suse" | "opensuse" | "opensuse-leap" | "opensuse-tumbleweed" | "sles" => {
                            return Self::SuseLinux
                        }
                        _ => (),
                    }
                }
            }
        }
        Self::OtherLinux
    }

    pub fn is_macos(&self) -> bool {
        matches!(self, HostPlatform::MacOs)
    }

    pub fn install_cmd(
        &self,
        pkg_arch: &str,
        pkg_deb: &str,
        pkg_fed: &str,
        pkg_mac: &str,
    ) -> String {
        match self {
            HostPlatform::ArchLinux => format!("sudo pacman -S --needed {pkg_arch}"),
            HostPlatform::DebianLinux => format!("sudo apt install {pkg_deb}"),
            HostPlatform::FedoraLinux => format!("sudo dnf install {pkg_fed}"),
            HostPlatform::SuseLinux => {
                let name = match pkg_fed {
                    "libusb1-devel" => "libusb-1_0-devel",
                    "qt6-qtdeclarative-devel" => "qt6-declarative-devel",
                    "qt6-qtsvg-devel" => "qt6-svg-devel",
                    "libimobiledevice-utils" => "libimobiledevice-tools",
                    other => other,
                };
                format!("sudo zypper install {name}")
            }
            HostPlatform::MacOs if pkg_mac.starts_with("xcode-") => pkg_mac.into(),
            HostPlatform::MacOs => format!("brew install {pkg_mac}"),
            _ => format!("Install {pkg_arch} / {pkg_deb}"),
        }
    }
}

pub fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
pub fn command_path(name: &str) -> Option<std::path::PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .filter(|d| d.is_absolute())
        .map(|d| d.join(name))
        .find(|p| executable(p))
}

fn check_cmd(cmd: &str, version_arg: &str) -> (bool, String) {
    let Some(path) = command_path(cmd) else {
        return (false, "Not found in PATH".into());
    };
    if matches!(
        cmd,
        "irecovery" | "ideviceenterrecovery" | "usbmuxd" | "zenity" | "pkexec"
    ) {
        return (true, path.display().to_string());
    }
    let ver = Command::new(cmd)
        .arg(version_arg)
        .output()
        .ok()
        .map(|o| {
            let s = if !o.stdout.is_empty() {
                String::from_utf8_lossy(&o.stdout)
            } else {
                String::from_utf8_lossy(&o.stderr)
            };
            s.lines().next().unwrap_or("Installed").trim().to_string()
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Installed".to_string());
    (true, ver)
}

fn check_pkg_config(pkg: &str) -> (bool, String) {
    let out = Command::new("pkg-config")
        .args(["--modversion", pkg])
        .output();
    match out {
        Ok(o) if o.status.success() => {
            (true, String::from_utf8_lossy(&o.stdout).trim().to_string())
        }
        _ => (false, "Not found via pkg-config".to_string()),
    }
}

/// Checks all system tools, native libraries, and surrealra1n prerequisites.
pub fn check_all_dependencies(surrealra1n_path: Option<&Path>) -> Vec<DependencyItem> {
    let platform = HostPlatform::detect();
    let mut items = Vec::new();

    // CLI tools required by surrealra1n.sh
    let cli_specs: &[(&str, &str, bool, &str, &str, &str, &str)] = &[
        ("bash", "--version", true, "bash", "bash", "bash", "bash"),
        (
            "ideviceinfo",
            "-v",
            true,
            "libimobiledevice",
            "libimobiledevice-utils",
            "libimobiledevice-utils",
            "libimobiledevice",
        ),
        (
            "idevice_id",
            "-v",
            true,
            "libimobiledevice",
            "libimobiledevice-utils",
            "libimobiledevice-utils",
            "libimobiledevice",
        ),
        (
            "idevicepair",
            "-v",
            false,
            "libimobiledevice",
            "libimobiledevice-utils",
            "libimobiledevice-utils",
            "libimobiledevice",
        ),
        (
            "ideviceenterrecovery",
            "",
            false,
            "libimobiledevice",
            "libimobiledevice-utils",
            "libimobiledevice-utils",
            "libimobiledevice",
        ),
        (
            "usbmuxd",
            "--version",
            true,
            "usbmuxd",
            "usbmuxd",
            "usbmuxd",
            "usbmuxd",
        ),
        (
            "irecovery",
            "--version",
            false,
            "libirecovery",
            "irecovery",
            "libirecovery-utils",
            "libirecovery",
        ),
        ("git", "--version", true, "git", "git", "git", "git"),
        ("curl", "--version", true, "curl", "curl", "curl", "curl"),
        ("jq", "--version", true, "jq", "jq", "jq", "jq"),
        ("bc", "--version", true, "bc", "bc", "bc", "bc"),
        (
            "aria2c",
            "--version",
            false,
            "aria2",
            "aria2",
            "aria2",
            "aria2",
        ),
        (
            "zenity",
            "--version",
            false,
            "zenity",
            "zenity",
            "zenity",
            "zenity",
        ),
        (
            "gcc",
            "--version",
            true,
            "gcc",
            "gcc",
            "gcc",
            "xcode-select --install",
        ),
        (
            "make",
            "--version",
            true,
            "make",
            "make",
            "make",
            "xcode-select --install",
        ),
        ("unzip", "-v", true, "unzip", "unzip", "unzip", "unzip"),
        ("tar", "--version", true, "tar", "tar", "tar", "tar"),
        (
            "python3",
            "--version",
            true,
            "python",
            "python3",
            "python3",
            "python3",
        ),
        (
            "pkexec",
            "--version",
            false,
            "polkit",
            "policykit-1",
            "polkit",
            "(macOS osascript)",
        ),
    ];

    for (cmd, ver_arg, required, arch, deb, fed, mac) in cli_specs {
        let (installed, detail) = check_cmd(cmd, ver_arg);
        items.push(DependencyItem {
            name: (*cmd).to_string(),
            category: "CLI Tool".to_string(),
            required: *required,
            installed,
            version_or_detail: detail,
            install_hint: platform.install_cmd(arch, deb, fed, mac),
        });
    }

    // Native pkg-config libraries
    let lib_specs: &[(&str, bool, &str, &str, &str, &str)] = &[
        (
            "libimobiledevice-1.0",
            false,
            "libimobiledevice",
            "libimobiledevice-dev",
            "libimobiledevice-devel",
            "libimobiledevice",
        ),
        (
            "libusbmuxd-2.0",
            false,
            "libusbmuxd",
            "libusbmuxd-dev",
            "libusbmuxd-devel",
            "libusbmuxd",
        ),
        (
            "libplist-2.0",
            false,
            "libplist",
            "libplist-dev",
            "libplist-devel",
            "libplist",
        ),
        (
            "libusb-1.0",
            true,
            "libusb",
            "libusb-1.0-0-dev",
            "libusb1-devel",
            "libusb",
        ),
        (
            "Qt6Quick",
            true,
            "qt6-declarative",
            "qt6-declarative-dev",
            "qt6-qtdeclarative-devel",
            "qt",
        ),
        (
            "Qt6Svg",
            true,
            "qt6-svg",
            "qt6-svg-dev",
            "qt6-qtsvg-devel",
            "qt",
        ),
        (
            "wayland-client",
            false,
            "wayland",
            "libwayland-dev",
            "wayland-devel",
            "",
        ),
        ("xcb", false, "libxcb", "libxcb1-dev", "libxcb-devel", ""),
        (
            "libirecovery-1.0",
            false,
            "libirecovery",
            "libirecovery-1.0-dev",
            "libirecovery-devel",
            "libirecovery",
        ),
    ];

    for (lib, required, arch, deb, fed, mac) in lib_specs {
        if platform.is_macos() && mac.is_empty() {
            continue;
        }
        let (installed, detail) = check_pkg_config(lib);
        items.push(DependencyItem {
            name: (*lib).to_string(),
            category: "Build (pkg-config)".to_string(),
            required: *required,
            installed,
            version_or_detail: detail,
            install_hint: platform.install_cmd(arch, deb, fed, mac),
        });
    }

    if cfg!(target_os = "linux") {
        let version = Command::new("getconf")
            .arg("GNU_LIBC_VERSION")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned());
        items.push(DependencyItem {
            name: "glibc".into(),
            category: "Runtime".into(),
            required: false,
            installed: version.is_some(),
            version_or_detail: version.unwrap_or_default(),
            install_hint: "Unknown runtime. Build on the target distribution.".into(),
        });
    }
    // Check surrealra1n script & core internal binaries
    if let Some(root) = surrealra1n_path {
        let script = root.join("surrealra1n.sh");
        items.push(DependencyItem {
            name: "surrealra1n.sh".to_string(),
            category: "Backend".to_string(),
            required: true,
            installed: executable(&script),
            version_or_detail: if script.is_file() {
                script.display().to_string()
            } else {
                format!("Missing in {}", root.display())
            },
            install_hint: "git clone -b main https://github.com/pwnerblu/surrealra1n".to_string(),
        });
        let fr = root.join("futurerestore").join("futurerestore");
        items.push(DependencyItem {
            name: "futurerestore (backend bin)".to_string(),
            category: "Backend".to_string(),
            required: false,
            installed: fr.is_file(),
            version_or_detail: if fr.is_file() {
                "Downloaded".to_string()
            } else {
                "Downloaded on first surrealra1n.sh launch".to_string()
            },
            install_hint: "Run surrealra1n once to fetch runtime binaries.".to_string(),
        });
    }

    items
}

#[test]
fn distro_families_use_identifiers_only() {
    use HostPlatform::*;
    for (id, expected) in [
        ("arch", ArchLinux),
        ("ubuntu", DebianLinux),
        ("linuxmint", DebianLinux),
        ("debian", DebianLinux),
        ("fedora", FedoraLinux),
        ("opensuse-tumbleweed", SuseLinux),
        ("custom", OtherLinux),
    ] {
        assert_eq!(
            HostPlatform::from_os_release(&format!("NAME=Research arch\nID=\"{id}\"")),
            expected
        );
    }
    assert_eq!(
        HostPlatform::from_os_release("ID_LIKE=\"ubuntu debian\""),
        DebianLinux
    );
    assert!(SuseLinux
        .install_cmd("", "", "git", "")
        .ends_with("zypper install git"));
}
