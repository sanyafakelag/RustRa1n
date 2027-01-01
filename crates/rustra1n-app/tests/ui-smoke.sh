#!/bin/bash
set -eu
cd "$(dirname "$0")/../../.."
dir=$(mktemp -d)
echo "Test output in $dir"
export RUSTRA1N_TEST_SANDBOX=1 QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_FORCE_STDERR_LOGGING=1
export XDG_DATA_HOME="$dir/data" XDG_CONFIG_HOME="$dir/config" XDG_CACHE_HOME="$dir/cache"
mkdir -p "$dir/backend" "$dir/config/rustra1n" "$dir/bin"
cat > "$dir/config/rustra1n/settings.json" <<JSON
{"surrealra1n_path":"$dir/backend","preferred_branch":"main","ipsw_directory":"$dir","log_directory":"$dir/logs","theme":"dark","auto_save_logs":true,"legacy_apfs_handling":false,"max_log_files":2}
JSON
cat > "$dir/bin/ideviceinfo" <<'MOCK'
#!/bin/sh
if test -f waiting.png || test -f switched; then exit 1; fi
echo "ProductType: iPhone12,5"
echo "HardwareModel: D431AP"
echo "DeviceName: Studio test phone"
echo "DeviceEnclosureColor: Midnight Green"
echo "ProductVersion: 17.3.1"
echo "BuildVersion: 21D61"
echo "UniqueChipID: 1234567"
echo "UniqueDeviceID: 00000000-ABCD1234567890AB"
MOCK
cat > "$dir/bin/irecovery" <<'MOCK'
#!/bin/sh
if test -f legacy.png; then
    echo "PRODUCT: iPad5,3"
    echo "MODE: DFU"
    echo "PWND: false"
elif test -f waiting.png; then
    echo "PRODUCT: iPhone6,1"
    echo "MODE: Recovery"
elif test -f switched; then
    echo "PRODUCT: iPhone12,5"
    echo "ECID: 0x000000000012d687"
    echo "MODE: $(cat switched)"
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
chmod +x "$dir/bin/ideviceenterrecovery" "$dir/bin/ideviceinfo" "$dir/bin/irecovery"
export PATH="$dir/bin:$PATH"
cat > "$dir/backend/surrealra1n.sh" <<'MOCK'
#!/bin/bash
CURRENT_VERSION="v2.3.4"
printf '\033[32mProgress: 42%%\033[0m\n'
read -r -p "Continue? (y/N): " answer
test "$answer" = n || exit 1
echo "Detecting device"
echo "Checking firmware compatibility"
echo "Put your device into recovery mode, then continue"
read -r -p "Press enter to continue once Device is in Recovery" answer
test -f ../switched || exit 1
echo "Instructions will begin in:"
sleep 0.6
echo DFU > ../switched
sleep 0.8
echo "Device is now in DFU mode!"
MOCK
chmod +x "$dir/backend/surrealra1n.sh"
cargo build --offline -p rustra1n-app --no-default-features --example ui_smoke --message-format=json > "$dir/artifacts"
binary=$(python3 -c 'import json,sys; print([j["executable"] for j in map(json.loads,sys.stdin) if j.get("executable")][-1])' < "$dir/artifacts")
cd "$dir"
timeout 30 "$binary" > result.log 2>&1 || { cat result.log; exit 1; }
cat result.log
grep -q "Device is now in DFU mode" logs/*.pty
grep -q UI_SMOKE_OK result.log
test "$(find . -name '*.png' | wc -l)" -ge 13
grep -q '"theme": "light"' config/rustra1n/settings.json
grep -q '"accent_color": "teal"' config/rustra1n/settings.json
grep -q 'Progress: 42%' export.log
! grep -Ei 'QML |qrc:|error|failed|warning|QObject::' result.log
