use anyhow::Result;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Writes an isolated mock backend shell script into `dest` purely for automated tests.
/// It never interacts with real USB devices, sudo, or network resources.
pub fn write_mock_backend_script(dest: &Path) -> Result<()> {
    let script = r#"#!/bin/bash
echo -e "\x1b[32msurrealra1n - mock-v2.3.4\x1b[0m"
echo "Checking for required dependencies..."
echo "Options:"
echo "1. Downgrade Options"
echo "2. Misc Utilities"
echo "3. surrealSSHRD (A12/A13)"
echo "4. Switch to development branch"
echo "5. Exit"
read -p "Please input an option (1-5): " choice
echo "Selected: $choice"
if [ "$choice" = "1" ]; then
    echo "Downloading firmware..."
    echo "Progress: 50%"
    echo "Progress: 100%"
    read -p "Are you sure you want to continue? (y/N): " confirm
    echo "Confirm: $confirm"
fi
echo "Device should now boot"
exit 0
"#;
    fs::write(dest, script)?;
    let mut perms = fs::metadata(dest)?.permissions();
    perms.set_mode(0o755);
    fs::set_permissions(dest, perms)?;
    Ok(())
}
