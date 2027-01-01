import QtQuick
import QtQuick.Controls
import org.rustra1n.ui 1.0

Main {
    id: shell
    width: 1152
    height: 800
    property int step: 0
    property var pages: ["overview", "ipsw", "downgrade", "restore", "boot", "sshrd", "tools", "operation", "guided", "recovery", "countdown", "detected", "settings", "compact", "waiting", "legacy", "ipad"]
    function find(item, name) {
        if (item.objectName === name) return item
        for (const child of item.children) {
            const found = find(child, name)
            if (found) return found
        }
        return null
    }
    function check(ok, message) {
        if (!ok) {
            console.error("FAILED", message)
            Qt.exit(1)
            throw Error(message)
        }
    }
    Timer {
        id: tick
        running: true
        interval: 420
        onTriggered: {
            const b = shell.backend
            const label = shell.pages[shell.step]
            console.log("Testing", label, b.device_mode, b.device_image_key)
            if (label === "overview") {
                shell.check(!shell.allowed("restore_blobs") && !shell.allowed("restore_a7_1033") && !shell.allowed("sshrd_a12"), "unsafe action available")
                shell.check(!shell.allowed("tethered_downgrade"), "missing firmware")
                shell.check(b.device_model_name === "iPhone 11 Pro Max" && b.device_image_key === "iphone11promax_midnightgreen", "model mapping")
                shell.check(shell.find(shell.contentItem, "deviceImage").status === Image.Ready, "PNG")
            }
            if (label === "boot") shell.check(shell.find(shell.contentItem,"bootVersions").currentText === "15.1","boot choice")
            if (label === "downgrade") {
                const toggle = shell.find(shell.contentItem,"legacySwitch")
                shell.check(!toggle.checked,"default APFS")
                toggle.click()
                shell.check(b.setting_legacy_apfs,"APFS binding")
                toggle.click()
            }
            if (label === "guided") {
                shell.check(b.prompt_kind==="enter" && JSON.parse(b.stages_json).length === 3,"stage history")
                b.send_operation_input("",false)
                shell.check(b.prompt_active,"premature Recovery response")
                const action = shell.find(shell.Overlay.overlay,"guidedAction")
                shell.check(action && action.visible && action.enabled,"Recovery dialog")
                action.click()
            }
            if (label === "recovery") {
                b.refresh_device()
                shell.check(b.device_mode === "Recovery" && shell.matchesPhone(shell.sessionPhone),"Recovery handoff")
                shell.find(shell.Overlay.overlay,"guidedAction").click()
            }
            if (label === "countdown") shell.check(shell.dfuGuideOpen && shell.dfuPopup.step===1, "guide not open")
            if (label === "detected") {
                b.refresh_device()
                shell.check(b.device_mode === "DFU" && shell.dfuPopup.success && shell.matchesPhone(shell.sessionPhone),"DFU detection")
                shell.dfuGuideOpen=false
            }
            if (label === "operation") {
                shell.check(b.prompt_active && b.prompt_kind === "yesno", "missing prompt")
                shell.check(b.operation_progress === 42 && !b.operation_output.includes("\x1b"), "progress or ANSI")
                const search = shell.find(shell.contentItem, "searchLog")
                const filter = shell.find(shell.contentItem, "logFilter")
                filter.currentIndex = 3
                search.text = "progress"
                shell.check(shell.find(shell.contentItem, "consoleText").text.includes("42%"), "console search")
            }
            const capture = label === "countdown" ? shell.dfuPopup.contentItem : shell.find(shell.contentItem,"appContent")
            capture.grabToImage(function(result){
                shell.check(result.saveToFile(label + ".png"), "capture")
                if (label === "operation") b.send_operation_input("n", false)
                if (label === "settings") {
                    shell.check(b.operation_state === "Completed", "mock exit")
                    b.export_logs(b.setting_ipsw_dir + "/export.log")
                }
                if (++shell.step >= shell.pages.length){
                    console.log("UI_SMOKE_OK")
                    Qt.quit()
                    return
                }
                const page = shell.pages[shell.step]
                shell.currentPage = ["recovery","countdown","detected"].includes(page) ? "guided" : shell.step < 13 ? page : "overview"
                if (page === "ipsw") shell.dfuGuideOpen = true
                if (page === "downgrade") shell.dfuGuideOpen = false
                if (page === "restore") b.set_theme("light")
                if (page === "tools") {
                    b.change_accent("teal")
                    shell.openConfirm("interactive", "Test confirmation", "Test session", "Test")
                    shell.check(shell.confirmationPopup.visible && !b.operation_active, "confirmation guard")
                }
                if (page === "operation") {
                    shell.check(b.setting_backend_path.endsWith("/backend") && b.backend_version === "v2.3.4" && b.setting_backend_path === b.setting_ipsw_dir+"/backend", "test installation")
                    shell.confirmationPopup.close()
                    shell.sessionPhone = shell.phone()
                    shell.guidedKey = "tethered_boot"
                    b.start_operation("interactive")
                }
                if (page === "compact") { shell.width = 800; shell.height = 600 }
                if (page === "waiting") {
                    shell.width = 1152; shell.height = 800
                    b.device_connected = false
                    b.device_image_key = ""
                }
                if (page === "legacy" || page === "ipad") {
                    b.refresh_device()
                    shell.check(b.device_mode === (page === "legacy" ? "Recovery" : "DFU"), "mode change")
                    shell.check(b.device_image_key === (page === "legacy" ? "iphone5s_spacegray" : "ipadair2_spacegray"), "model change")
                    shell.check(b.device_name === "Unavailable", "stale name")
                }
                tick.restart()
            })
        }
    }
}
