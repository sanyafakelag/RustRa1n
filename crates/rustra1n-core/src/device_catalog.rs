use crate::models::{ChipFamily, DeviceCatalogEntry, DeviceFormFactor};

/// Exact supported device catalog derived directly from surrealra1n.sh v2.3.4 / v2.4-beta3.
/// Do not invent devices or versions not present in the upstream script.
pub static DEVICE_CATALOG: &[DeviceCatalogEntry] = &[
    // A7 iPhones
    DeviceCatalogEntry {
        product_type: "iPhone6,1",
        marketing_name: "iPhone 5s (GSM)",
        board_id: "n51ap",
        chip: ChipFamily::A7,
        form_factor: DeviceFormFactor::IPhoneHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "A7 devices may have issues pwning on Linux; macOS is recommended by surrealra1n.",
        supports_a7_1033_ota: true,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: true,
    },
    DeviceCatalogEntry {
        product_type: "iPhone6,2",
        marketing_name: "iPhone 5s (Global)",
        board_id: "n53ap",
        chip: ChipFamily::A7,
        form_factor: DeviceFormFactor::IPhoneHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "A7 devices may have issues pwning on Linux; macOS is recommended by surrealra1n.",
        supports_a7_1033_ota: true,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: true,
    },
    // A7 iPads
    DeviceCatalogEntry {
        product_type: "iPad4,1",
        marketing_name: "iPad Air (Wi-Fi)",
        board_id: "j71ap",
        chip: ChipFamily::A7,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: false,
        supported_by_surrealra1n: true,
        support_notes: "A7 devices may have issues pwning on Linux; macOS is recommended by surrealra1n.",
        supports_a7_1033_ota: true,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad4,2",
        marketing_name: "iPad Air (Cellular)",
        board_id: "j72ap",
        chip: ChipFamily::A7,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "A7 devices may have issues pwning on Linux; macOS is recommended by surrealra1n.",
        supports_a7_1033_ota: true,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad4,3",
        marketing_name: "iPad Air (China)",
        board_id: "j73ap",
        chip: ChipFamily::A7,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "A7 devices may have issues pwning on Linux; macOS is recommended by surrealra1n.",
        supports_a7_1033_ota: true,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad4,4",
        marketing_name: "iPad mini 2 (Wi-Fi)",
        board_id: "j85ap",
        chip: ChipFamily::A7,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: false,
        supported_by_surrealra1n: true,
        support_notes: "A7 devices may have issues pwning on Linux; macOS is recommended by surrealra1n.",
        supports_a7_1033_ota: true,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad4,5",
        marketing_name: "iPad mini 2 (Cellular)",
        board_id: "j86ap",
        chip: ChipFamily::A7,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "A7 devices may have issues pwning on Linux; macOS is recommended by surrealra1n.",
        supports_a7_1033_ota: true,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad4,6",
        marketing_name: "iPad mini 2 (China)",
        board_id: "j87ap",
        chip: ChipFamily::A7,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "iOS 10.3.3 OTA restore is not listed for iPad4,6 in surrealra1n.sh.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    // Unsupported iPad mini 3 (explicitly rejected in surrealra1n.sh)
    DeviceCatalogEntry {
        product_type: "iPad4,7",
        marketing_name: "iPad mini 3 (Wi-Fi)",
        board_id: "j85map",
        chip: ChipFamily::A7,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: false,
        supported_by_surrealra1n: false,
        support_notes: "iPad mini 3 is not supported yet in surrealra1n.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad4,8",
        marketing_name: "iPad mini 3 (Cellular)",
        board_id: "j86map",
        chip: ChipFamily::A7,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: false,
        support_notes: "iPad mini 3 is not supported yet in surrealra1n.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad4,9",
        marketing_name: "iPad mini 3 (China)",
        board_id: "j87map",
        chip: ChipFamily::A7,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: false,
        support_notes: "iPad mini 3 is not supported yet in surrealra1n.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    // A8 / A8X devices
    DeviceCatalogEntry {
        product_type: "iPhone7,2",
        marketing_name: "iPhone 6",
        board_id: "n61ap",
        chip: ChipFamily::A8,
        form_factor: DeviceFormFactor::IPhoneHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Supported for tethered downgrades and SHSH restores (check SEP compatibility).",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: true,
    },
    DeviceCatalogEntry {
        product_type: "iPhone7,1",
        marketing_name: "iPhone 6 Plus",
        board_id: "n56ap",
        chip: ChipFamily::A8,
        form_factor: DeviceFormFactor::IPhoneHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Supported for tethered downgrades and SHSH restores (check SEP compatibility).",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: true,
    },
    DeviceCatalogEntry {
        product_type: "iPod7,1",
        marketing_name: "iPod touch (6th generation)",
        board_id: "n102ap",
        chip: ChipFamily::A8,
        form_factor: DeviceFormFactor::IPodTouch,
        has_baseband: false,
        supported_by_surrealra1n: true,
        support_notes: "Special tethered iOS 13/14 upgrade requires macOS in surrealra1n.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: true,
        supports_ios8_tethered: true,
    },
    DeviceCatalogEntry {
        product_type: "iPad5,1",
        marketing_name: "iPad mini 4 (Wi-Fi)",
        board_id: "j96ap",
        chip: ChipFamily::A8,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: false,
        supported_by_surrealra1n: true,
        support_notes: "Special iPadOS 16 upgrade (iPadOS 17 on development branch) requires macOS.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: true,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad5,2",
        marketing_name: "iPad mini 4 (Cellular)",
        board_id: "j97ap",
        chip: ChipFamily::A8,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Supported for tethered downgrades and SHSH restores.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad5,3",
        marketing_name: "iPad Air 2 (Wi-Fi)",
        board_id: "j81ap",
        chip: ChipFamily::A8X,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: false,
        supported_by_surrealra1n: true,
        support_notes: "SHSH restores below iOS 13 are blocked by SEP incompatibility in surrealra1n.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: true,
    },
    DeviceCatalogEntry {
        product_type: "iPad5,4",
        marketing_name: "iPad Air 2 (Cellular)",
        board_id: "j82ap",
        chip: ChipFamily::A8X,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "SHSH restores below iOS 13 are blocked by SEP incompatibility in surrealra1n.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    // A11 iPhones
    DeviceCatalogEntry {
        product_type: "iPhone10,1",
        marketing_name: "iPhone 8 (Global)",
        board_id: "d20ap",
        chip: ChipFamily::A11,
        form_factor: DeviceFormFactor::IPhoneHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Uses Volume Down + Power DFU flow. SHSH restores to iOS 11-14.2 are SEP-incompatible.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPhone10,4",
        marketing_name: "iPhone 8 (GSM)",
        board_id: "d201ap",
        chip: ChipFamily::A11,
        form_factor: DeviceFormFactor::IPhoneHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Uses Volume Down + Power DFU flow. SHSH restores to iOS 11-14.2 are SEP-incompatible.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPhone10,2",
        marketing_name: "iPhone 8 Plus (Global)",
        board_id: "d21ap",
        chip: ChipFamily::A11,
        form_factor: DeviceFormFactor::IPhoneHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Uses Volume Down + Power DFU flow. SHSH restores to iOS 11-14.2 are SEP-incompatible.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPhone10,5",
        marketing_name: "iPhone 8 Plus (GSM)",
        board_id: "d211ap",
        chip: ChipFamily::A11,
        form_factor: DeviceFormFactor::IPhoneHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Uses Volume Down + Power DFU flow. SHSH restores to iOS 11-14.2 are SEP-incompatible.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPhone10,3",
        marketing_name: "iPhone X (Global)",
        board_id: "d22ap",
        chip: ChipFamily::A11,
        form_factor: DeviceFormFactor::IPhoneNotch,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Uses Volume Down + Power DFU flow. SHSH restores 14.3-15.x warn of activation loss.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPhone10,6",
        marketing_name: "iPhone X (GSM)",
        board_id: "d221ap",
        chip: ChipFamily::A11,
        form_factor: DeviceFormFactor::IPhoneNotch,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Uses Volume Down + Power DFU flow. SHSH restores 14.3-15.x warn of activation loss.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    // A12 iPhones & iPads
    DeviceCatalogEntry {
        product_type: "iPhone11,2",
        marketing_name: "iPhone XS",
        board_id: "d321ap",
        chip: ChipFamily::A12,
        form_factor: DeviceFormFactor::IPhoneNotch,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A12 tethered downgrade requires Pi Pico with usbliter8 firmware.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPhone11,4",
        marketing_name: "iPhone XS Max",
        board_id: "d331ap",
        chip: ChipFamily::A12,
        form_factor: DeviceFormFactor::IPhoneNotch,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A12 tethered downgrade requires Pi Pico with usbliter8 firmware.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPhone11,6",
        marketing_name: "iPhone XS Max (China)",
        board_id: "d331pap",
        chip: ChipFamily::A12,
        form_factor: DeviceFormFactor::IPhoneNotch,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A12 tethered downgrade requires Pi Pico with usbliter8 firmware.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPhone11,8",
        marketing_name: "iPhone XR",
        board_id: "n841ap",
        chip: ChipFamily::A12,
        form_factor: DeviceFormFactor::IPhoneNotch,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A12 tethered downgrade requires Pi Pico with usbliter8 firmware.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad11,1",
        marketing_name: "iPad mini (5th generation, Wi-Fi)",
        board_id: "j210ap",
        chip: ChipFamily::A12,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: false,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A12 flow requires Pi Pico with usbliter8 firmware. surrealSSHRD requires macOS.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad11,2",
        marketing_name: "iPad mini (5th generation, Cellular)",
        board_id: "j211ap",
        chip: ChipFamily::A12,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A12 flow requires Pi Pico with usbliter8 firmware. surrealSSHRD requires macOS.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad11,3",
        marketing_name: "iPad Air (3rd generation, Wi-Fi)",
        board_id: "j217ap",
        chip: ChipFamily::A12,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: false,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A12 flow requires Pi Pico with usbliter8 firmware. surrealSSHRD requires macOS.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad11,4",
        marketing_name: "iPad Air (3rd generation, Cellular)",
        board_id: "j218ap",
        chip: ChipFamily::A12,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A12 flow requires Pi Pico with usbliter8 firmware. surrealSSHRD requires macOS.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad11,6",
        marketing_name: "iPad (8th generation, Wi-Fi)",
        board_id: "j171aap",
        chip: ChipFamily::A12,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: false,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A12 flow requires Pi Pico with usbliter8 firmware. surrealSSHRD requires macOS.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad11,7",
        marketing_name: "iPad (8th generation, Cellular)",
        board_id: "j172aap",
        chip: ChipFamily::A12,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A12 flow requires Pi Pico with usbliter8 firmware. surrealSSHRD requires macOS.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    // A13 iPhones & iPads
    DeviceCatalogEntry {
        product_type: "iPhone12,1",
        marketing_name: "iPhone 11",
        board_id: "n104ap",
        chip: ChipFamily::A13,
        form_factor: DeviceFormFactor::IPhoneNotch,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A13 flow requires Pi Pico with usbliter8 firmware. iOS 15 and lower downgrades are marked broken in surrealra1n v2.3.4.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPhone12,3",
        marketing_name: "iPhone 11 Pro",
        board_id: "d421ap",
        chip: ChipFamily::A13,
        form_factor: DeviceFormFactor::IPhoneNotch,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A13 flow requires Pi Pico with usbliter8 firmware. iOS 15 and lower downgrades are marked broken in surrealra1n v2.3.4.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPhone12,5",
        marketing_name: "iPhone 11 Pro Max",
        board_id: "d431ap",
        chip: ChipFamily::A13,
        form_factor: DeviceFormFactor::IPhoneNotch,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A13 flow requires Pi Pico with usbliter8 firmware. iOS 15 and lower downgrades are marked broken in surrealra1n v2.3.4.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPhone12,8",
        marketing_name: "iPhone SE (2nd generation)",
        board_id: "d79ap",
        chip: ChipFamily::A13,
        form_factor: DeviceFormFactor::IPhoneHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A13 flow requires Pi Pico with usbliter8 firmware. iOS 15 and lower downgrades are marked broken in surrealra1n v2.3.4.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: true,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad12,1",
        marketing_name: "iPad (9th generation, Wi-Fi)",
        board_id: "j181ap",
        chip: ChipFamily::A13,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: false,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A13 flow requires Pi Pico with usbliter8 firmware. iOS 15 and lower downgrades are marked broken in surrealra1n v2.3.4.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
    DeviceCatalogEntry {
        product_type: "iPad12,2",
        marketing_name: "iPad (9th generation, Cellular)",
        board_id: "j182ap",
        chip: ChipFamily::A13,
        form_factor: DeviceFormFactor::IPadHome,
        has_baseband: true,
        supported_by_surrealra1n: true,
        support_notes: "Advanced A13 flow requires Pi Pico with usbliter8 firmware. iOS 15 and lower downgrades are marked broken in surrealra1n v2.3.4.",
        supports_a7_1033_ota: false,
        supports_sshrd_a12: false,
        supports_mini4_ipados16: false,
        supports_touch6_ios13_14: false,
        supports_ios8_tethered: false,
    },
];

pub fn lookup_device(product_type: &str) -> Option<&'static DeviceCatalogEntry> {
    DEVICE_CATALOG
        .iter()
        .find(|entry| entry.product_type.eq_ignore_ascii_case(product_type.trim()))
}

pub fn infer_form_factor(product_type: &str) -> DeviceFormFactor {
    if let Some(entry) = lookup_device(product_type) {
        return entry.form_factor;
    }
    let lower = product_type.to_ascii_lowercase();
    if lower.starts_with("ipod") {
        DeviceFormFactor::IPodTouch
    } else if lower.starts_with("ipad") {
        if lower.starts_with("ipad8,")
            || lower.starts_with("ipad13,")
            || lower.starts_with("ipad14,")
        {
            DeviceFormFactor::IPadModern
        } else {
            DeviceFormFactor::IPadHome
        }
    } else if lower.starts_with("iphone") {
        if lower.starts_with("iphone10,3")
            || lower.starts_with("iphone10,6")
            || lower.starts_with("iphone11,")
            || lower.starts_with("iphone12,1")
            || lower.starts_with("iphone12,3")
            || lower.starts_with("iphone12,5")
            || lower.starts_with("iphone13,")
            || lower.starts_with("iphone14,")
            || lower.starts_with("iphone15,")
            || lower.starts_with("iphone16,")
            || lower.starts_with("iphone17,")
        {
            DeviceFormFactor::IPhoneNotch
        } else {
            DeviceFormFactor::IPhoneHome
        }
    } else {
        DeviceFormFactor::None
    }
}

/// Visual asset and approximate screen aperture geometry for a real Apple device mockup PNG.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceVisualSpec {
    pub image_key: String,
    pub enclosure_color: Option<String>,
    /// Screen aperture insets (top, right, bottom, left) as fractions 0.0..1.0.
    pub inset_top: f32,
    pub inset_right: f32,
    pub inset_bottom: f32,
    pub inset_left: f32,
    /// Corner radius as fraction of screen width.
    pub corner_ratio: f32,
}

/// Resolves a numeric/string `DeviceEnclosureColor` or `DeviceColor` from lockdownd.
/// Returns `None` if unknown so the UI never fabricates a color.
fn normalize_color_code(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "#3b3b3c" | "#1f2020" | "#2b2b2c" | "#171e27" | "black" | "space gray"
        | "spacegrey" | "graphite" => Some("spacegray"),
        "2" | "#e1e4e3" | "#e4e7e8" | "#f5f4f0" | "#fbf7f4" | "#fafafa" | "white" | "silver"
        | "starlight" => Some("silver"),
        "3" | "#e1ccb5" | "#f4e8ce" | "#fad7bd" | "#d4c5b3" | "gold" => Some("gold"),
        "4" | "#4e5851" | "#576856" | "midnight green" | "green" | "#ade0cd" => Some("green"),
        "5" | "#4c94b3" | "#48aee6" | "blue" => Some("blue"),
        "6" | "#ff6e5a" | "coral" => Some("coral"),
        "7" | "#f9d045" | "#ffe681" | "yellow" => Some("yellow"),
        "8" | "#d1cdda" | "purple" => Some("purple"),
        "9" | "product(red)" | "red" | "#ba0c2e" | "#a5282c" => Some("red"),
        _ => None,
    }
}

fn friendly_color_label(code: &str) -> Option<&'static str> {
    match code {
        "spacegray" => Some("Space Gray"),
        "silver" => Some("Silver"),
        "gold" => Some("Gold"),
        "green" => None,
        "blue" => Some("Blue"),
        "coral" => Some("Coral"),
        "yellow" => Some("Yellow"),
        "purple" => Some("Purple"),
        "red" => Some("(PRODUCT)RED"),
        _ => None,
    }
}

/// These entries provide portraits and labels only, never operation capabilities.
pub(crate) fn visual_only_model(product: &str) -> Option<(&'static str, &'static str)> {
    match product {
        "iPhone15,2" => Some(("iPhone 14 Pro", "iphone14pro_black")),
        "iPhone15,3" => Some(("iPhone 14 Pro Max", "iphone14promax_black")),
        _ => None,
    }
}

/// Resolves the exact local PNG image key and screen aperture coordinates for any Apple ProductType.
/// Zero network requests; returns an empty key for unknown devices.
pub fn resolve_device_visual(product_type: &str, color_code: Option<&str>) -> DeviceVisualSpec {
    let pt = lookup_device(product_type)
        .map(|d| d.product_type)
        .unwrap_or(product_type.trim());
    let parsed_color = color_code.and_then(normalize_color_code);
    let enclosure_color = match parsed_color {
        Some("green") if matches!(pt, "iPhone12,3" | "iPhone12,5") => Some("Midnight Green"),
        Some("green") if pt == "iPhone12,1" => Some("Green"),
        Some("spacegray") if matches!(pt, "iPhone12,1" | "iPhone11,8" | "iPhone12,8") => {
            Some("Black")
        }
        Some("silver") if matches!(pt, "iPhone12,1" | "iPhone11,8" | "iPhone12,8") => Some("White"),
        other => other.and_then(friendly_color_label),
    }
    .map(str::to_owned);

    // Helper for neutral dark fallback when color is unavailable or variant not bundled
    let pick = |family: &str, allowed: &[&str], default: &str| -> String {
        let chosen = parsed_color
            .filter(|c| allowed.contains(c))
            .unwrap_or(default);
        format!("{family}_{chosen}")
    };

    // Exact model-to-image mapping covering every model supported by surrealra1n
    match pt {
        // iPhone 5s (A7)
        "iPhone6,1" | "iPhone6,2" => DeviceVisualSpec {
            image_key: pick("iphone5s", &["spacegray", "silver", "gold"], "spacegray"),
            enclosure_color,
            inset_top: 0.148,
            inset_right: 0.074,
            inset_bottom: 0.139,
            inset_left: 0.083,
            corner_ratio: 0.008,
        },
        // iPhone 6 (A8)
        "iPhone7,2" => DeviceVisualSpec {
            image_key: pick("iphone6", &["spacegray", "silver", "gold"], "spacegray"),
            enclosure_color,
            inset_top: 0.123,
            inset_right: 0.059,
            inset_bottom: 0.124,
            inset_left: 0.061,
            corner_ratio: 0.008,
        },
        // iPhone 6 Plus (A8)
        "iPhone7,1" => DeviceVisualSpec {
            image_key: pick("iphone6plus", &["spacegray", "silver", "gold"], "spacegray"),
            enclosure_color,
            inset_top: 0.115,
            inset_right: 0.063,
            inset_bottom: 0.117,
            inset_left: 0.066,
            corner_ratio: 0.008,
        },
        // iPhone 8 (A11) & iPhone SE 2nd gen (A13)
        "iPhone10,1" | "iPhone10,4" | "iPhone12,8" => {
            let color = match parsed_color {
                Some("silver") => "white",
                Some("red") => "red",
                _ => "black",
            };
            DeviceVisualSpec {
                image_key: if pt == "iPhone12,8" {
                    format!("iphonese2_{color}")
                } else if parsed_color == Some("gold") {
                    "iphone8_gold".into()
                } else {
                    format!("iphone8_{color}")
                },
                enclosure_color,
                inset_top: 0.1245,
                inset_right: 0.0659,
                inset_bottom: 0.1245,
                inset_left: 0.0659,
                corner_ratio: 0.008,
            }
        }
        // iPhone 8 Plus (A11)
        "iPhone10,2" | "iPhone10,5" => {
            let color = match parsed_color {
                Some("silver") => "white",
                Some("gold") => "gold",
                Some("red") => "red",
                _ => "black",
            };
            DeviceVisualSpec {
                image_key: format!("iphone8plus_{color}"),
                enclosure_color,
                inset_top: 0.120,
                inset_right: 0.065,
                inset_bottom: 0.120,
                inset_left: 0.063,
                corner_ratio: 0.008,
            }
        }
        // iPhone X (A11)
        "iPhone10,3" | "iPhone10,6" => DeviceVisualSpec {
            image_key: pick("iphonex", &["spacegray", "silver"], "spacegray"),
            enclosure_color,
            inset_top: 0.032,
            inset_right: 0.062,
            inset_bottom: 0.031,
            inset_left: 0.062,
            corner_ratio: 0.11,
        },
        // iPhone XS (A12)
        "iPhone11,2" => DeviceVisualSpec {
            image_key: pick("iphonexs", &["spacegray", "silver", "gold"], "spacegray"),
            enclosure_color,
            inset_top: 0.030,
            inset_right: 0.063,
            inset_bottom: 0.030,
            inset_left: 0.063,
            corner_ratio: 0.11,
        },
        // iPhone XS Max (A12)
        "iPhone11,4" | "iPhone11,6" => DeviceVisualSpec {
            image_key: pick("iphonexsmax", &["spacegray", "silver", "gold"], "spacegray"),
            enclosure_color,
            inset_top: 0.027,
            inset_right: 0.058,
            inset_bottom: 0.027,
            inset_left: 0.058,
            corner_ratio: 0.105,
        },
        // iPhone XR (A12)
        "iPhone11,8" => {
            let color = match parsed_color {
                Some("silver") => "white",
                Some("blue") => "blue",
                Some("coral") => "coral",
                Some("yellow") => "yellow",
                Some("red") => "red",
                _ => "black",
            };
            DeviceVisualSpec {
                image_key: format!("iphonexr_{color}"),
                enclosure_color,
                inset_top: 0.0374,
                inset_right: 0.0739,
                inset_bottom: 0.0374,
                inset_left: 0.0739,
                corner_ratio: 0.11,
            }
        }
        // iPhone 11 (A13)
        "iPhone12,1" => {
            let color = match parsed_color {
                Some("silver") => "white",
                Some("green") => "green",
                Some("purple") => "purple",
                Some("yellow") => "yellow",
                Some("red") => "red",
                _ => "black",
            };
            DeviceVisualSpec {
                image_key: format!("iphone11_{color}"),
                enclosure_color,
                inset_top: 0.0374,
                inset_right: 0.0739,
                inset_bottom: 0.0374,
                inset_left: 0.0739,
                corner_ratio: 0.11,
            }
        }
        // iPhone 11 Pro (A13)
        "iPhone12,3" => {
            let color = match parsed_color {
                Some("silver") => "silver",
                Some("gold") => "gold",
                Some("green") => "midnightgreen",
                _ => "spacegray",
            };
            DeviceVisualSpec {
                image_key: format!("iphone11pro_{color}"),
                enclosure_color,
                inset_top: 0.0309,
                inset_right: 0.0631,
                inset_bottom: 0.0309,
                inset_left: 0.0631,
                corner_ratio: 0.115,
            }
        }
        // iPhone 11 Pro Max (A13)
        "iPhone12,5" => {
            let color = match parsed_color {
                Some("silver") => "silver",
                Some("gold") => "gold",
                Some("green") => "midnightgreen",
                _ => "spacegray",
            };
            DeviceVisualSpec {
                image_key: format!("iphone11promax_{color}"),
                enclosure_color,
                inset_top: 0.0283,
                inset_right: 0.0573,
                inset_bottom: 0.0283,
                inset_left: 0.0573,
                corner_ratio: 0.11,
            }
        }
        // iPod touch 6th gen (A8)
        "iPod7,1" => {
            let color = if parsed_color == Some("silver") {
                "silver"
            } else {
                "black"
            };
            DeviceVisualSpec {
                image_key: format!("ipodtouch6_{color}"),
                enclosure_color,
                inset_top: 0.148,
                inset_right: 0.074,
                inset_bottom: 0.139,
                inset_left: 0.083,
                corner_ratio: 0.008,
            }
        }
        // iPad Air / mini 2 (A7)
        "iPad4,1" | "iPad4,2" | "iPad4,3" | "iPad4,4" | "iPad4,5" | "iPad4,6" => {
            let color = if parsed_color == Some("silver") {
                "white"
            } else {
                "black"
            };
            DeviceVisualSpec {
                image_key: if matches!(pt, "iPad4,1" | "iPad4,2" | "iPad4,3") {
                    format!("ipadair_{color}")
                } else {
                    format!("ipadmini2_{color}")
                },
                enclosure_color,
                inset_top: 0.088,
                inset_right: 0.101,
                inset_bottom: 0.089,
                inset_left: 0.098,
                corner_ratio: 0.005,
            }
        }
        // iPad mini 3/4/5, Air 2/3 (Touch ID)
        "iPad4,7" | "iPad4,8" | "iPad4,9" | "iPad5,1" | "iPad5,2" | "iPad5,3" | "iPad5,4"
        | "iPad11,1" | "iPad11,2" | "iPad11,3" | "iPad11,4" => DeviceVisualSpec {
            image_key: pick(
                match pt {
                    "iPad4,7" | "iPad4,8" | "iPad4,9" => "ipadmini3",
                    "iPad5,1" | "iPad5,2" => "ipadmini4",
                    "iPad11,1" | "iPad11,2" => "ipadmini5",
                    "iPad11,3" | "iPad11,4" => "ipadair3",
                    _ => "ipadair2",
                },
                &["spacegray", "silver", "gold"],
                "spacegray",
            ),
            enclosure_color,
            inset_top: 0.091,
            inset_right: 0.066,
            inset_bottom: 0.089,
            inset_left: 0.064,
            corner_ratio: 0.005,
        },
        // iPad 8th gen (A12)
        "iPad11,6" | "iPad11,7" => DeviceVisualSpec {
            image_key: pick("ipadgen8", &["spacegray", "silver", "gold"], "spacegray"),
            enclosure_color,
            inset_top: 0.0854,
            inset_right: 0.0523,
            inset_bottom: 0.0854,
            inset_left: 0.0523,
            corner_ratio: 0.006,
        },
        // iPad 9th gen (A13)
        "iPad12,1" | "iPad12,2" => DeviceVisualSpec {
            image_key: pick("ipadgen9", &["spacegray", "silver"], "spacegray"),
            enclosure_color,
            inset_top: 0.0854,
            inset_right: 0.0523,
            inset_bottom: 0.0854,
            inset_left: 0.0523,
            corner_ratio: 0.006,
        },
        // A generic photograph would imply we identified an unknown model.
        _ => DeviceVisualSpec {
            image_key: visual_only_model(pt)
                .map(|(_, key)| key.to_owned())
                .unwrap_or_default(),
            enclosure_color: None,
            inset_top: 0.03,
            inset_right: 0.06,
            inset_bottom: 0.03,
            inset_left: 0.06,
            corner_ratio: 0.11,
        },
    }
}

#[test]
fn every_catalog_visual_is_bundled() {
    let qrc = include_str!("../../rustra1n-app/assets/resources.qrc");
    for device in DEVICE_CATALOG {
        for code in [
            None,
            Some("1"),
            Some("2"),
            Some("3"),
            Some("4"),
            Some("5"),
            Some("6"),
            Some("7"),
            Some("8"),
            Some("9"),
            Some("unknown"),
        ] {
            let spec = resolve_device_visual(device.product_type, code);
            let name = format!("devices/{}.png", spec.image_key);
            assert!(
                qrc.contains(&name)
                    && std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../rustra1n-app/assets")
                        .join(name)
                        .is_file(),
                "{} {:?}",
                device.product_type,
                code
            );
        }
    }
}

#[test]
fn separate_front_designs_and_unknown_fallback() {
    let ids = [
        "iPhone6,1",
        "iPhone7,1",
        "iPhone7,2",
        "iPhone10,1",
        "iPhone10,2",
        "iPhone12,8",
        "iPhone10,3",
        "iPhone11,2",
        "iPhone11,4",
        "iPhone11,8",
        "iPhone12,1",
        "iPhone12,3",
        "iPhone12,5",
        "iPhone15,2",
        "iPhone15,3",
        "iPod7,1",
        "iPad4,1",
        "iPad4,4",
        "iPad4,7",
        "iPad5,1",
        "iPad5,3",
        "iPad11,1",
        "iPad11,3",
        "iPad11,6",
        "iPad12,1",
    ];
    let mut keys = std::collections::HashSet::new();
    for id in ids {
        let key = resolve_device_visual(id, None).image_key;
        assert!(include_str!("../../rustra1n-app/assets/resources.qrc")
            .contains(&format!("devices/{key}.png")));
        assert!(keys.insert(key), "{id}");
    }
    assert!(lookup_device("iPhone15,2").is_none());
    assert!(resolve_device_visual("iPhone 14 Pro", None)
        .image_key
        .is_empty());
}
