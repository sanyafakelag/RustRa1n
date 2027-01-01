use crate::device_catalog::{infer_form_factor, lookup_device, resolve_device_visual};
use crate::models::{ChipFamily, DeviceInfo, DeviceMode, UsbDiagnosticItem};
use rusb::{Context, UsbContext};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

const APPLE_VENDOR_ID: u16 = 0x05AC;
const PID_DFU: u16 = 0x1227;
const PID_RECOVERY_OLD: u16 = 0x1280;
const PID_RECOVERY: u16 = 0x1281;
const PID_RECOVERY_2: u16 = 0x1282;
const PID_RECOVERY_3: u16 = 0x1283;
const PID_WTF: u16 = 0x1222;

/// Detect the currently connected Apple device across Normal, Recovery, DFU, and Pwned DFU modes.
/// Never fabricates missing fields: anything unavailable remains `None`.
pub fn detect_device() -> DeviceInfo {
    detect_device_with_backend(None)
}

fn usb_mode(pid: u16) -> Option<DeviceMode> {
    Some(match pid {
        PID_DFU => DeviceMode::Dfu,
        PID_WTF => DeviceMode::Unknown,
        PID_RECOVERY_OLD | PID_RECOVERY | PID_RECOVERY_2 | PID_RECOVERY_3 => DeviceMode::Recovery,
        0x12A0..=0x12AF => DeviceMode::Normal,
        _ => return None,
    })
}

// Containers and desktop sandboxes can see sysfs without access to USB handles.
fn sysfs_device(root: &std::path::Path) -> Option<DeviceInfo> {
    for entry in std::fs::read_dir(root).ok()?.flatten() {
        let path = entry.path();
        let read = |field| {
            std::fs::read_to_string(path.join(field))
                .ok()
                .map(|s| s.trim().to_owned())
        };
        if !read("idVendor").is_some_and(|id| id.eq_ignore_ascii_case("05ac")) {
            continue;
        }
        let Some(pid) = read("idProduct").and_then(|id| u16::from_str_radix(&id, 16).ok()) else {
            continue;
        };
        let Some(mode) = usb_mode(pid) else { continue };
        return Some(DeviceInfo {
            mode,
            usb_vid: Some(APPLE_VENDOR_ID),
            usb_pid: Some(pid),
            model_name: read("product"),
            detection_source: "Linux sysfs".into(),
            support_notes: "ProductType unavailable. Compatibility unknown.".into(),
            diagnostic_message: Some(
                if mode == DeviceMode::Normal {
                    "USB detected. Unlock and trust this computer, then check access to usbmuxd."
                } else {
                    "USB detected. Check USB permissions and irecovery for model information."
                }
                .into(),
            ),
            ..Default::default()
        });
    }
    None
}

/// Same as `detect_device`, but also checks `<surrealra1n_path>/bin/irecovery` if present.
pub fn detect_device_with_backend(surrealra1n_path: Option<&std::path::Path>) -> DeviceInfo {
    #[cfg(all(feature = "libimobiledevice", not(rustra1n_no_libimobiledevice_ffi)))]
    if let Some(info) = detect_via_libimobiledevice_ffi() {
        return info;
    }

    if let Some(info) = detect_via_ideviceinfo_cli() {
        return info;
    }

    let sysfs = sysfs_device(std::path::Path::new("/sys/bus/usb/devices"));
    if let Some(info) = detect_via_irecovery_cli(surrealra1n_path) {
        return info;
    }

    if let Some(info) = detect_via_libusb() {
        return info;
    }

    sysfs.unwrap_or_default()
}

fn enrich_from_catalog(info: &mut DeviceInfo) {
    if let Some(pt) = info.product_type.as_deref() {
        let visual = resolve_device_visual(pt, info.device_color_code.as_deref());
        info.device_image_key = visual.image_key;
        info.enclosure_color = visual.enclosure_color;
        info.screen_inset_top = visual.inset_top;
        info.screen_inset_right = visual.inset_right;
        info.screen_inset_bottom = visual.inset_bottom;
        info.screen_inset_left = visual.inset_left;
        info.screen_corner_ratio = visual.corner_ratio;

        if let Some(entry) = lookup_device(pt) {
            info.model_name = Some(entry.marketing_name.to_string());
            if info.board_id.is_none() {
                info.board_id = Some(entry.board_id.to_string());
            }
            info.chip_family = entry.chip;
            info.cpu = Some(entry.chip.label().to_string());
            info.form_factor = entry.form_factor;
            info.supported_by_surrealra1n = entry.supported_by_surrealra1n;
            info.support_notes = entry.support_notes.to_string();
            info.has_baseband = Some(entry.has_baseband);
            info.supports_a7_1033_ota = entry.supports_a7_1033_ota;
            info.supports_sshrd_a12 = entry.supports_sshrd_a12;
            info.supports_mini4_ipados16 = entry.supports_mini4_ipados16;
            info.supports_touch6_ios13_14 = entry.supports_touch6_ios13_14;
        } else {
            if let Some((name, _)) = crate::device_catalog::visual_only_model(pt) {
                info.model_name = Some(name.to_owned());
            }
            info.form_factor = infer_form_factor(pt);
            info.supported_by_surrealra1n = false;
            info.support_notes = format!("{pt} is not listed as supported in surrealra1n.");
        }
    }
}

fn parse_ecid_decimal_to_hex(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with("0x") || trimmed.starts_with("0X") {
        trimmed.to_string()
    } else if let Ok(val) = trimmed.parse::<u64>() {
        format!("0x{val:X}")
    } else {
        trimmed.to_string()
    }
}

fn parse_ideviceinfo_output(output: &str, paired: bool) -> Option<DeviceInfo> {
    if output.trim().is_empty()
        || output.contains("No device found!")
        || output.contains("ERROR: No device found")
    {
        return None;
    }

    let mut info = DeviceInfo {
        mode: DeviceMode::Normal,
        detection_source: if paired {
            "ideviceinfo".to_string()
        } else {
            "ideviceinfo -s".to_string()
        },
        paired: Some(paired),
        ..DeviceInfo::default()
    };

    let mut enclosure_code: Option<String> = None;
    let mut device_color_code: Option<String> = None;

    for line in output.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        if val.is_empty() {
            continue;
        }
        match key {
            "ProductType" => info.product_type = Some(val.to_string()),
            "ProductVersion" => info.ios_version = Some(val.to_string()),
            "BuildVersion" => info.build_number = Some(val.to_string()),
            "UniqueChipID" => info.ecid = Some(parse_ecid_decimal_to_hex(val)),
            "UniqueDeviceID" => info.udid = Some(val.to_string()),
            "ApNonce" | "APNonce" => info.ap_nonce = Some(val.into()),
            "SerialNumber" => info.serial_number = Some(val.to_string()),
            "HardwareModel" => info.board_id = Some(val.to_string()),
            "DeviceName" => info.device_name = Some(val.to_string()),
            "DeviceEnclosureColor" => enclosure_code = Some(val.to_string()),
            "DeviceColor" => device_color_code = Some(val.to_string()),
            _ => {}
        }
    }

    info.device_color_code = enclosure_code.or(device_color_code);

    if info.product_type.is_none() && info.udid.is_none() && info.ecid.is_none() {
        return None;
    }

    enrich_from_catalog(&mut info);
    Some(info)
}

fn detect_via_ideviceinfo_cli() -> Option<DeviceInfo> {
    if let Ok(out) = Command::new("ideviceinfo").output() {
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        if out.status.success() && !stdout.contains("No device found!") {
            if let Some(info) = parse_ideviceinfo_output(&stdout, true) {
                return Some(info);
            }
        }
        // Device connected but unpaired/locked: try `ideviceinfo -s` like surrealra1n.sh does
        if !stdout.contains("No device found!") && !stderr.contains("No device found!") {
            if let Ok(out_s) = Command::new("ideviceinfo").arg("-s").output() {
                let stdout_s = String::from_utf8_lossy(&out_s.stdout);
                if out_s.status.success() && !stdout_s.contains("No device found!") {
                    if let Some(mut info) = parse_ideviceinfo_output(&stdout_s, false) {
                        info.diagnostic_message = Some(
                            "Device is connected in simple mode. Unlock and tap 'Trust This Computer' for full metadata."
                                .to_string(),
                        );
                        return Some(info);
                    }
                }
            }
        }
    }
    None
}

fn parse_irecovery_output(output: &str, source: &str) -> Option<DeviceInfo> {
    if output.trim().is_empty() || output.contains("ERROR: Unable to connect") {
        return None;
    }

    let mut info = DeviceInfo {
        mode: DeviceMode::Unknown,
        detection_source: source.to_string(),
        ..DeviceInfo::default()
    };

    for line in output.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        if val.is_empty() {
            continue;
        }
        match key {
            "PRODUCT" if val.contains(',') => info.product_type = Some(val.to_string()),
            "MODEL" => info.board_id = Some(val.to_string()),
            "ECID" => info.ecid = Some(parse_ecid_decimal_to_hex(val)),
            "NONC" => info.ap_nonce = Some(val.to_string()),
            "SRNM" => info.serial_number = Some(val.to_string()),
            "PWND"
                if !matches!(
                    val.to_ascii_lowercase().as_str(),
                    "false" | "none" | "no" | "0" | "n/a"
                ) =>
            {
                info.pwnd_tag = Some(val.to_string());
            }
            "MODE" => {
                info.mode = match val.to_ascii_lowercase().as_str() {
                    "recovery" => DeviceMode::Recovery,
                    "dfu" => DeviceMode::Dfu,

                    _ => DeviceMode::Unknown,
                };
            }
            _ => {}
        }
    }

    if info.mode == DeviceMode::Dfu && info.pwnd_tag.is_some() {
        info.mode = DeviceMode::PwnedDfu;
    }
    if info.product_type.is_none() && info.ecid.is_none() {
        return None;
    }

    enrich_from_catalog(&mut info);
    Some(info)
}

fn detect_via_irecovery_cli(surrealra1n_path: Option<&std::path::Path>) -> Option<DeviceInfo> {
    let mut candidates = vec![("irecovery".to_string(), "irecovery".to_string())];
    if let Some(base) = surrealra1n_path {
        let bin = base.join("bin").join("irecovery");
        if base.is_absolute()
            && base.join("surrealra1n.sh").is_file()
            && crate::dependency_checker::executable(&bin)
        {
            candidates.push((
                bin.to_string_lossy().to_string(),
                "surrealra1n/bin/irecovery".to_string(),
            ));
        }
    }

    for (cmd, label) in candidates {
        if let Ok(out) = Command::new(&cmd).arg("-q").output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(info) = parse_irecovery_output(&text, &label) {
                    return Some(info);
                }
            }
        }
    }
    None
}

fn parse_usb_serial_field(serial: &str, key: &str) -> Option<String> {
    let token = format!("{key}:");
    let start = serial.find(&token)?;
    let rest = &serial[start + token.len()..];
    let end = rest.find(' ').unwrap_or(rest.len());
    let val = rest[..end].trim();
    if val.is_empty() {
        None
    } else {
        Some(val.to_string())
    }
}

fn detect_via_libusb() -> Option<DeviceInfo> {
    let context = Context::new().ok()?;
    let devices = context.devices().ok()?;

    for device in devices.iter() {
        let Ok(desc) = device.device_descriptor() else {
            continue;
        };
        if desc.vendor_id() != APPLE_VENDOR_ID {
            continue;
        }
        let pid = desc.product_id();
        let Some(mode) = usb_mode(pid) else { continue };
        let mut info = DeviceInfo {
            mode,
            usb_vid: Some(desc.vendor_id()),
            usb_pid: Some(pid),
            detection_source: "libusb-1.0".to_string(),
            support_notes: "ProductType unavailable. Compatibility unknown.".into(),
            ..DeviceInfo::default()
        };

        // Try reading USB string descriptors if permissions allow (no root required when udev rules exist).
        if let Ok(handle) = device.open() {
            let timeout = Duration::from_millis(250);
            if let Ok(langs) = handle.read_languages(timeout) {
                if let Some(&lang) = langs.first() {
                    if let Ok(serial) = handle.read_serial_number_string(lang, &desc, timeout) {
                        if let Some(ecid) = parse_usb_serial_field(&serial, "ECID") {
                            info.ecid = Some(if ecid.starts_with("0x") {
                                ecid
                            } else {
                                format!("0x{ecid}")
                            });
                        }
                        if let Some(pwnd) = parse_usb_serial_field(&serial, "PWND")
                            .filter(|_| info.mode == DeviceMode::Dfu)
                        {
                            info.pwnd_tag = Some(pwnd);
                            info.mode = DeviceMode::PwnedDfu;
                        }
                        if let Some(srnm) = parse_usb_serial_field(&serial, "SRNM") {
                            info.serial_number = Some(srnm);
                        }
                        if let Some(cpid) = parse_usb_serial_field(&serial, "CPID") {
                            let chip = match cpid.to_ascii_lowercase().as_str() {
                                "8960" => ChipFamily::A7,
                                "7000" => ChipFamily::A8,
                                "7001" => ChipFamily::A8X,
                                "8015" => ChipFamily::A11,
                                "8020" => ChipFamily::A12,
                                "8030" => ChipFamily::A13,
                                _ => ChipFamily::Unknown,
                            };
                            if chip != ChipFamily::Unknown {
                                info.chip_family = chip;
                                info.cpu = Some(chip.label().to_string());
                            }
                        }
                        if mode == DeviceMode::Normal && serial.len() >= 24 {
                            info.udid = Some(serial.clone());
                        }
                    }
                    if let Ok(product) = handle.read_product_string(lang, &desc, timeout) {
                        if !product.trim().is_empty() {
                            info.model_name = Some(product);
                        }
                    }
                }
            }
        } else {
            info.diagnostic_message = Some(
                "Apple USB device detected, but USB descriptor access was denied. Check udev permissions or usbmuxd."
                    .to_string(),
            );
        }

        if info.mode == DeviceMode::Normal {
            if info.diagnostic_message.is_none() {
                info.diagnostic_message = Some(
                    "Detected via USB only. Ensure usbmuxd is running and device is unlocked/trusted."
                        .to_string(),
                );
            }
        } else if info.product_type.is_none() && info.diagnostic_message.is_none() {
            info.diagnostic_message = Some(
                "Detected in Recovery/DFU via libusb. Install libirecovery/irecovery for full Recovery/DFU fields (ProductType, NONC)."
                    .to_string(),
            );
        }

        enrich_from_catalog(&mut info);
        return Some(info);
    }

    None
}

/// Direct C FFI integration with `libimobiledevice-1.0` and `libplist-2.0`.
#[cfg(all(feature = "libimobiledevice", not(rustra1n_no_libimobiledevice_ffi)))]
fn detect_via_libimobiledevice_ffi() -> Option<DeviceInfo> {
    use std::ffi::{CStr, CString};
    use std::os::raw::{c_char, c_int, c_void};
    use std::ptr;

    #[repr(C)]
    struct IDevicePrivate {
        _private: [u8; 0],
    }
    #[repr(C)]
    struct LockdowndPrivate {
        _private: [u8; 0],
    }

    type IDeviceT = *mut IDevicePrivate;
    type LockdowndClientT = *mut LockdowndPrivate;
    type PlistT = *mut c_void;

    const IDEVICE_E_SUCCESS: c_int = 0;
    const LOCKDOWN_E_SUCCESS: c_int = 0;

    extern "C" {
        fn idevice_get_device_list(devices: *mut *mut *mut c_char, count: *mut c_int) -> c_int;
        fn idevice_device_list_free(devices: *mut *mut c_char) -> c_int;
        fn idevice_new(device: *mut IDeviceT, udid: *const c_char) -> c_int;
        fn idevice_free(device: IDeviceT) -> c_int;

        fn lockdownd_client_new_with_handshake(
            device: IDeviceT,
            client: *mut LockdowndClientT,
            label: *const c_char,
        ) -> c_int;
        fn lockdownd_client_new(
            device: IDeviceT,
            client: *mut LockdowndClientT,
            label: *const c_char,
        ) -> c_int;
        fn lockdownd_client_free(client: LockdowndClientT) -> c_int;
        fn lockdownd_get_value(
            client: LockdowndClientT,
            domain: *const c_char,
            key: *const c_char,
            value: *mut PlistT,
        ) -> c_int;

        fn plist_get_string_val(node: PlistT, val: *mut *mut c_char);
        fn plist_get_uint_val(node: PlistT, val: *mut u64);
        fn plist_free(node: PlistT);
        fn free(ptr: *mut c_void);
    }

    unsafe fn get_str(client: LockdowndClientT, key: &str) -> Option<String> {
        let c_key = CString::new(key).ok()?;
        let mut node: PlistT = ptr::null_mut();
        if lockdownd_get_value(client, ptr::null(), c_key.as_ptr(), &mut node) != LOCKDOWN_E_SUCCESS
            || node.is_null()
        {
            return None;
        }
        let mut val_ptr: *mut c_char = ptr::null_mut();
        plist_get_string_val(node, &mut val_ptr);
        let result = if !val_ptr.is_null() {
            let s = CStr::from_ptr(val_ptr).to_string_lossy().into_owned();
            free(val_ptr as *mut c_void);
            if s.is_empty() {
                None
            } else {
                Some(s)
            }
        } else {
            None
        };
        plist_free(node);
        result
    }

    unsafe fn get_u64(client: LockdowndClientT, key: &str) -> Option<u64> {
        let c_key = CString::new(key).ok()?;
        let mut node: PlistT = ptr::null_mut();
        if lockdownd_get_value(client, ptr::null(), c_key.as_ptr(), &mut node) != LOCKDOWN_E_SUCCESS
            || node.is_null()
        {
            return None;
        }
        let mut val: u64 = 0;
        plist_get_uint_val(node, &mut val);
        plist_free(node);
        if val == 0 {
            None
        } else {
            Some(val)
        }
    }

    unsafe {
        let mut list: *mut *mut c_char = ptr::null_mut();
        let mut count: c_int = 0;
        if idevice_get_device_list(&mut list, &mut count) != IDEVICE_E_SUCCESS
            || count <= 0
            || list.is_null()
        {
            if !list.is_null() {
                idevice_device_list_free(list);
            }
            return None;
        }

        let first_ptr = *list;
        if first_ptr.is_null() {
            idevice_device_list_free(list);
            return None;
        }
        let udid = CStr::from_ptr(first_ptr).to_string_lossy().into_owned();
        let c_udid = CString::new(udid.as_str()).ok();
        idevice_device_list_free(list);

        let mut device: IDeviceT = ptr::null_mut();
        let udid_ptr = c_udid.as_ref().map(|c| c.as_ptr()).unwrap_or(ptr::null());
        if idevice_new(&mut device, udid_ptr) != IDEVICE_E_SUCCESS || device.is_null() {
            return None;
        }

        let label = CString::new("RustRa1n").unwrap();
        let mut client: LockdowndClientT = ptr::null_mut();
        let mut paired = true;
        if lockdownd_client_new_with_handshake(device, &mut client, label.as_ptr())
            != LOCKDOWN_E_SUCCESS
            || client.is_null()
        {
            paired = false;
            client = ptr::null_mut();
            if lockdownd_client_new(device, &mut client, label.as_ptr()) != LOCKDOWN_E_SUCCESS
                || client.is_null()
            {
                idevice_free(device);
                return None;
            }
        }

        let enclosure_code = get_str(client, "DeviceEnclosureColor");
        let color_code = get_str(client, "DeviceColor");

        let mut info = DeviceInfo {
            mode: DeviceMode::Normal,
            udid: Some(udid),
            device_name: get_str(client, "DeviceName"),
            product_type: get_str(client, "ProductType"),
            ios_version: get_str(client, "ProductVersion"),
            build_number: get_str(client, "BuildVersion"),
            board_id: get_str(client, "HardwareModel"),
            serial_number: get_str(client, "SerialNumber"),
            ecid: get_u64(client, "UniqueChipID").map(|v| format!("0x{v:X}")),
            device_color_code: enclosure_code.or(color_code),
            detection_source: if paired {
                "libimobiledevice-1.0 (FFI)".to_string()
            } else {
                "libimobiledevice-1.0 (unpaired)".to_string()
            },
            paired: Some(paired),
            ..DeviceInfo::default()
        };

        if !paired {
            info.diagnostic_message = Some(
                "Device is connected but not yet trusted/paired. Unlock the device and accept 'Trust This Computer'."
                    .to_string(),
            );
        }

        lockdownd_client_free(client);
        idevice_free(device);

        enrich_from_catalog(&mut info);
        Some(info)
    }
}

fn mux_status(normal_visible: bool) -> UsbDiagnosticItem {
    use std::os::unix::net::UnixStream;
    let (ok, status, detail) = if normal_visible {
        (true, "Available", "Normal-mode communication confirmed.")
    } else {
        match UnixStream::connect("/var/run/usbmuxd") {
            Ok(_) => (
                true,
                "Reachable",
                "The usbmuxd socket accepted a connection.",
            ),
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => (
                false,
                "Access denied",
                "Socket access blocked. Check session and sandbox permissions.",
            ),
            Err(e) if e.kind() == std::io::ErrorKind::ConnectionRefused => (
                false,
                "Unreachable",
                "The socket exists but refused a connection.",
            ),
            Err(_) => (
                false,
                "Unverified",
                "No accessible socket. Some systems start usbmuxd on demand.",
            ),
        }
    };
    UsbDiagnosticItem {
        label: "usbmuxd".into(),
        ok,
        status: status.into(),
        detail: detail.into(),
    }
}

fn scan_sysfs_apple_usb() -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/bus/usb/devices") else {
        return found;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let p = entry.path();
        let Ok(vid) = std::fs::read_to_string(p.join("idVendor")) else {
            continue;
        };
        if !vid.trim().eq_ignore_ascii_case("05ac") {
            continue;
        }
        let pid = std::fs::read_to_string(p.join("idProduct"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "????".to_string());
        let prod = std::fs::read_to_string(p.join("product"))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let label = if prod.is_empty() {
            format!("05ac:{pid}")
        } else {
            format!("05ac:{pid} ({prod})")
        };
        found.push(label);
    }
    found.sort();
    found
}

/// Runs USB and daemon diagnostics for Settings / Tools screens.
pub fn run_usb_diagnostics(surrealra1n_path: Option<&std::path::Path>) -> Vec<UsbDiagnosticItem> {
    let info = detect_device_with_backend(surrealra1n_path);
    diagnostics_for(surrealra1n_path, &info)
}

pub fn diagnostics_for(
    surrealra1n_path: Option<&std::path::Path>,
    info: &DeviceInfo,
) -> Vec<UsbDiagnosticItem> {
    let mut items = Vec::new();
    // 2. Check Apple USB devices via libusb + Linux sysfs fallback
    let mut libusb_found = Vec::new();
    let libusb_err = match Context::new().and_then(|c| c.devices()) {
        Ok(devices) => {
            for dev in devices.iter() {
                if let Ok(desc) = dev.device_descriptor() {
                    if desc.vendor_id() == APPLE_VENDOR_ID {
                        let pid = desc.product_id();
                        let access = if dev.open().is_ok() {
                            "rw"
                        } else {
                            "no-access"
                        };
                        libusb_found.push(format!(
                            "05ac:{pid:04x} (bus {}, addr {}, {access})",
                            dev.bus_number(),
                            dev.address()
                        ));
                    }
                }
            }
            None
        }
        Err(err) => Some(err.to_string()),
    };

    let sysfs_found = scan_sysfs_apple_usb();
    let idevice_ids: Vec<String> = Command::new("idevice_id")
        .arg("-l")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(|l| l.to_string())
                .collect()
        })
        .unwrap_or_default();

    let normal_visible =
        !idevice_ids.is_empty() || (info.mode == DeviceMode::Normal && info.paired.is_some());
    items.push(mux_status(normal_visible));
    let combined_ok = info.mode.is_connected()
        || !libusb_found.is_empty()
        || !sysfs_found.is_empty()
        || !idevice_ids.is_empty();
    let combined_status = if !libusb_found.is_empty() {
        format!("{} found", libusb_found.len())
    } else if !sysfs_found.is_empty() {
        format!("{} found (sysfs)", sysfs_found.len())
    } else if !idevice_ids.is_empty() {
        format!("{} via usbmuxd", idevice_ids.len())
    } else if info.mode.is_connected() {
        info.mode.as_str().into()
    } else if libusb_err.is_some() {
        "Error".to_string()
    } else {
        "None connected".to_string()
    };

    let combined_detail = if !libusb_found.is_empty() {
        libusb_found.join("; ")
    } else if !sysfs_found.is_empty() {
        sysfs_found.join("; ")
    } else if !idevice_ids.is_empty() {
        format!("UDID: {}", idevice_ids.join(", "))
    } else if info.mode.is_connected() {
        info.detection_source.clone()
    } else if let Some(err) = libusb_err {
        format!("libusb failed to enumerate devices: {err}")
    } else {
        "Connect an iPhone, iPad, or iPod touch via USB data cable.".to_string()
    };

    items.push(UsbDiagnosticItem {
        label: "Apple USB devices".to_string(),
        status: combined_status,
        ok: combined_ok,
        detail: combined_detail,
    });

    let not_needed = info.mode.is_connected() && info.mode != DeviceMode::Normal;
    items.push(UsbDiagnosticItem {
        label: "libimobiledevice".into(),
        status: if normal_visible {
            "Visible"
        } else if not_needed {
            "Not applicable"
        } else {
            "Unverified"
        }
        .into(),
        ok: normal_visible || not_needed,
        detail: if normal_visible {
            "Normal-mode device visible through usbmuxd."
        } else if not_needed {
            "Not used in Recovery or DFU mode."
        } else {
            "Normal-mode metadata is unavailable. Check pairing and USB permissions."
        }
        .into(),
    });
    let backend_irec = surrealra1n_path
        .map(|p| p.join("bin/irecovery"))
        .filter(|p| crate::dependency_checker::executable(p));
    let system_irec = crate::dependency_checker::command_path("irecovery").is_some();
    let irec_ok = backend_irec.is_some() || system_irec;
    items.push(UsbDiagnosticItem {
        label: "irecovery (Recovery/DFU query)".to_string(),
        status: if system_irec {
            "System PATH"
        } else if backend_irec.is_some() {
            "Backend binary"
        } else {
            "Missing"
        }
        .to_string(),
        ok: irec_ok,
        detail: if irec_ok {
            "Full Recovery/DFU metadata query (ProductType, NONC, PWND) available.".to_string()
        } else {
            "Falling back to libusb VID:PID detection. Install libirecovery or fetch surrealra1n binaries for full DFU info.".to_string()
        },
    });

    items
}

/// Spawns a lightweight background USB polling thread notifying the callback only when device state changes.
pub struct DeviceWatcher {
    stop_flag: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl DeviceWatcher {
    pub fn start<F>(
        interval: Duration,
        surrealra1n_path: Option<std::path::PathBuf>,
        mut on_change: F,
    ) -> Self
    where
        F: FnMut(DeviceInfo) + Send + 'static,
    {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop_flag);
        let paused = Arc::new(AtomicBool::new(false));
        let pause_flag = paused.clone();
        let handle = thread::Builder::new()
            .name("rustra1n-usb-watcher".to_string())
            .spawn(move || {
                let mut last: Option<DeviceInfo> = None;
                while !stop_clone.load(Ordering::Relaxed) {
                    if pause_flag.load(Ordering::Relaxed) {
                        last = None;
                        thread::sleep(Duration::from_millis(200));
                        continue;
                    }
                    let current = detect_device_with_backend(surrealra1n_path.as_deref());
                    if last.as_ref() != Some(&current) {
                        on_change(current.clone());
                        last = Some(current);
                    }
                    let mut slept = Duration::ZERO;
                    let step = Duration::from_millis(200);
                    while slept < interval && !stop_clone.load(Ordering::Relaxed) {
                        thread::sleep(step);
                        slept += step;
                    }
                }
            })
            .ok();
        Self {
            stop_flag,
            paused,
            handle,
        }
    }

    /// Avoid concurrent USB queries while the backend owns the restore transport.
    pub fn pause(&self, value: bool) {
        self.paused.store(value, Ordering::Relaxed);
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for DeviceWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ideviceinfo_normal_mode() {
        let sample = "\
DeviceName: sasha’s iPhone
ProductType: iPhone12,5
ProductVersion: 17.3.1
BuildVersion: 21D61
UniqueChipID: 885725839654958
UniqueDeviceID: 00008030-000325901E0A802E
SerialNumber: F2LTEST12345
HardwareModel: D431AP
DeviceColor: 1
";
        let info = parse_ideviceinfo_output(sample, false).expect("should parse");
        assert_eq!(info.mode, DeviceMode::Normal);
        assert_eq!(info.device_name.as_deref(), Some("sasha’s iPhone"));
        assert_eq!(info.model_name.as_deref(), Some("iPhone 11 Pro Max"));
        assert_eq!(info.product_type.as_deref(), Some("iPhone12,5"));
        assert_eq!(info.ios_version.as_deref(), Some("17.3.1"));
        assert_eq!(info.build_number.as_deref(), Some("21D61"));
        assert_eq!(info.chip_family, ChipFamily::A13);
        assert_eq!(info.device_image_key, "iphone11promax_spacegray");
        assert!(info.supported_by_surrealra1n);
    }

    #[test]
    fn resolves_distinct_device_images() {
        assert_eq!(
            resolve_device_visual("iPhone12,5", None).image_key,
            "iphone11promax_spacegray"
        );
        assert_eq!(
            resolve_device_visual("iPhone12,5", Some("4")).image_key,
            "iphone11promax_midnightgreen"
        );
        assert_eq!(
            resolve_device_visual("iPhone12,3", None).image_key,
            "iphone11pro_spacegray"
        );
        assert_eq!(
            resolve_device_visual("iPhone12,1", Some("8")).image_key,
            "iphone11_purple"
        );
        assert_eq!(
            resolve_device_visual("iPhone10,6", None).image_key,
            "iphonex_spacegray"
        );
        assert_eq!(
            resolve_device_visual("iPhone6,1", None).image_key,
            "iphone5s_spacegray"
        );
        assert_eq!(
            resolve_device_visual("iPad12,1", None).image_key,
            "ipadgen9_spacegray"
        );
        assert_eq!(
            resolve_device_visual("iPod7,1", None).image_key,
            "ipodtouch6_black"
        );
    }

    #[test]
    fn incomplete_query_never_confirms_recovery_or_dfu() {
        assert_eq!(usb_mode(PID_WTF), Some(DeviceMode::Unknown));
        for sample in [
            "ECID: 0xabc",
            "ECID: 0xabc\nMODE: WTF",
            "ECID: 0xabc\nPWND: yes",
        ] {
            assert_eq!(
                parse_irecovery_output(sample, "mock").unwrap().mode,
                DeviceMode::Unknown
            );
        }
    }

    #[test]
    fn parses_irecovery_pwned_dfu() {
        let sample = "\
CPID: 0x8015
ECID: 0x0011223344556677
PRODUCT: iPhone10,6
MODEL: d221ap
MODE: DFU
PWND: [checkm8]
NONC: abcdef012345
";
        let info = parse_irecovery_output(sample, "irecovery").expect("should parse");
        assert_eq!(info.mode, DeviceMode::PwnedDfu);
        assert_eq!(info.product_type.as_deref(), Some("iPhone10,6"));
        assert_eq!(info.pwnd_tag.as_deref(), Some("[checkm8]"));
        assert_eq!(info.ap_nonce.as_deref(), Some("abcdef012345"));
    }

    #[test]
    fn parses_usb_serial_tokens() {
        let serial = "CPID:8015 CPRV:11 CPFM:03 SCEP:01 BDID:06 ECID:0011223344556677 IBFL:3C PWND:[checkm8]";
        assert_eq!(
            parse_usb_serial_field(serial, "ECID").as_deref(),
            Some("0011223344556677")
        );
        assert_eq!(
            parse_usb_serial_field(serial, "PWND").as_deref(),
            Some("[checkm8]")
        );
        assert_eq!(
            parse_usb_serial_field(serial, "CPID").as_deref(),
            Some("8015")
        );
    }
}

#[test]
fn sysfs_detects_phone_without_mux_access() {
    let root = std::env::temp_dir().join(format!("rr-usb-{}", std::process::id()));
    let dev = root.join("1-2");
    std::fs::create_dir_all(&dev).unwrap();
    std::fs::write(dev.join("idVendor"), "05ac\n").unwrap();
    for (pid, mode) in [
        ("12a8", DeviceMode::Normal),
        ("1281", DeviceMode::Recovery),
        ("1227", DeviceMode::Dfu),
    ] {
        std::fs::write(dev.join("idProduct"), pid).unwrap();
        let info = sysfs_device(&root).unwrap();
        assert_eq!(info.mode, mode);
        assert!(info.product_type.is_none() && info.device_image_key.is_empty());
    }
    std::fs::write(dev.join("idProduct"), "0001").unwrap();
    assert!(sysfs_device(&root).is_none());
    std::fs::remove_dir_all(root).unwrap();
}
