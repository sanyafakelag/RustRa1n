#!/bin/bash
set -eu
cd "$(dirname "$0")/../../.."
theme=${RUSTRA1N_TEST_THEME:-dark}
case "$theme" in dark) end_theme=light ;; light) end_theme=dark ;; *) exit 2 ;; esac
dir=$(mktemp -d)
echo "Test output in $dir"
export RUSTRA1N_TEST_SANDBOX=1 QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_FORCE_STDERR_LOGGING=1
export XDG_DATA_HOME="$dir/data" XDG_CONFIG_HOME="$dir/config" XDG_CACHE_HOME="$dir/cache"
mkdir -p "$dir/backend" "$dir/config/rustra1n" "$dir/bin"
cat > "$dir/config/rustra1n/settings.json" <<JSON
{"surrealra1n_path":"$dir/backend","preferred_branch":"main","ipsw_directory":"$dir","log_directory":"$dir/logs","theme":"$theme","auto_save_logs":true,"legacy_apfs_handling":false,"max_log_files":2}
JSON
cat > "$dir/bin/ideviceinfo" <<'MOCK'
#!/bin/sh
if test -f waiting.png || { test -f switched && ! test -f exited.png; }; then exit 1; fi
echo "ProductType: iPhone12,5"
echo "HardwareModel: D431AP"
echo "DeviceName: Studio test phone"
echo "DeviceEnclosureColor: Midnight Green"
if test -f exited.png; then echo "ProductVersion: 15.1"; else echo "ProductVersion: 17.3.1"; fi
echo "BuildVersion: 21D61"
echo "UniqueChipID: 1234567"
echo "UniqueDeviceID: 00000000-ABCD1234567890AB"
MOCK
cat > "$dir/bin/irecovery" <<'MOCK'
#!/bin/sh
if test -f island.png; then
    echo "PRODUCT: iPhone99,9"
    echo "MODE: Recovery"
elif test -f touch.png; then
    echo "PRODUCT: iPhone15,2"
    echo "MODE: Recovery"
elif test -f ipad.png; then
    echo "PRODUCT: iPod7,1"
    echo "MODE: Recovery"
elif test -f legacy.png; then
    echo "PRODUCT: iPad5,3"
    echo "MODE: DFU"
    echo "PWND: false"
elif test -f waiting.png; then
    echo "PRODUCT: iPhone6,1"
    echo "MODE: Recovery"
elif test -f switched; then
    echo "PRODUCT: iPhone12,5"
    if test -f wrongDevice.png; then
        echo "ECID: 0x000000000012d687"
    else
        echo "ECID: 0x1234"
    fi
    echo "MODE: $(cat switched)"
    if test -f disconnected.png; then echo "PWND: yes"; fi
else
    exit 1
fi
MOCK
mkdir -p "$dir/backend/boot/iPhone12,5/15.1"
echo fixture > "$dir/backend/boot/iPhone12,5/15.1/iBSS.boot"
cat > "$dir/bin/ideviceenterrecovery" <<'MOCK'
#!/bin/sh
test "$1" = 00000000-ABCD1234567890AB || exit 1
echo Recovery > switched
MOCK
chmod +x "$dir/bin/ideviceinfo" "$dir/bin/irecovery"
# Only the fixtures can access device commands, even while a utility is missing.
for cmd in bash cat chmod sleep; do
    ln -s "$(type -P "$cmd")" "$dir/bin/$cmd"
done
cat > "$dir/backend/surrealra1n.sh" <<'MOCK'
#!/bin/bash
CURRENT_VERSION="v2.3.4"
# Each checkpoint follows a captured UI state, independent of rendering speed.
checkpoint() {
    until test -s "../$1.png"; do sleep 0.03; done
}
if test -f ../rejected.png; then
    echo "Checking if this device is in pwned DFU already"
    read -r answer
    exit 1
fi
if test -f ../confirmed.png; then
    echo "Checking if this device is in pwned DFU already"
    echo "Device has not pwned successfully"
    exit 0
fi
for n in {1..36}; do echo "Log line $n"; done
printf '\033[32mProgress: 42%%\033[0m\n'
read -r -p "Continue? (y/N): " answer
test "$answer" = n || exit 1
echo "Detecting device"
echo "Checking firmware compatibility"
echo "Preparing firmware"
checkpoint firmware
echo "You need to put your device into DFU mode."
read -r -p "Would you like instructions on how to do this? (y/n): " answer
test "$answer" = y || exit 1
echo "Put your device into recovery mode, then continue"
(checkpoint missingRecovery && chmod +x ../bin/ideviceenterrecovery) &
read -r -p "Press enter to continue once Device is in Recovery" answer
test -f ../switched || exit 1
echo "Instructions will begin in:"
checkpoint countdown
echo "Hold volume down + power buttons."
checkpoint hold
echo "Release the power button now, but keep holding volume down button."
checkpoint release
echo DFU > ../switched
echo "Device is now in DFU mode!"
echo "Checking if this device is in pwned DFU already"
read -r -p "Press enter to continue once device is pwned successfully AND reconnected to the computer" answer
echo "Device is pwned!"
checkpoint verified
echo "Preparing device"
checkpoint preparing
echo "Sending iBSS"
checkpoint sending
echo "Device should now boot"
checkpoint finalizing
exit 0
MOCK
chmod +x "$dir/backend/surrealra1n.sh"
cargo build --offline -p rustra1n-app --no-default-features --example ui_smoke --message-format=json > "$dir/artifacts"
binary=$(python3 -c 'import json,sys; print([j["executable"] for j in map(json.loads,sys.stdin) if j.get("executable")][-1])' < "$dir/artifacts")
cd "$dir"
timeout 90 env PATH="$dir/bin" "$binary" > result.log 2>&1 || { cat result.log; exit 1; }
cat result.log
grep -q "Device is now in DFU mode" logs/*.pty
grep -q UI_SMOKE_OK result.log
grep -q '"legacy_apfs_handling": false' config/rustra1n/settings.json
test "$(find . -name '*.png' | wc -l)" -ge 45
grep -q "\"theme\": \"$end_theme\"" config/rustra1n/settings.json
grep -q '"accent_color": "teal"' config/rustra1n/settings.json
grep -q 'Progress: 42%' export.log
! grep -v "^qml: Testing " result.log | grep -Ei 'QML |qrc:|error|failed|warning|QObject::'
