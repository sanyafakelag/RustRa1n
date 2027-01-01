import QtQuick
import QtQuick.Controls
import org.rustra1n.ui 1.0

Main {
    id: shell
    width: 1152
    height: 800
    property int step: 0
    property bool initialDark
    property var pages: ["overview", "ipsw", "downgrade", "switchOn", "switchDisabled", "restore", "boot", "sshrd", "tools", "review", "consent", "authorized", "operation", "firmware", "dfuRequest", "missingRecovery", "guided", "wrongDevice", "recovery", "countdown", "hold", "release", "detected", "disconnected", "reconnected", "verified", "preparing", "sending", "finalizing", "exited", "confirmed", "rejected", "cancel", "cancelled", "settings", "credits", "compact", "waiting", "legacy", "ipad", "touch", "island", "unknown", "bootDisconnected", "ramdiskDisconnected"]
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
            const guide = shell.find(shell.contentItem, "guidedPage")
            console.log("Testing", label, b.device_mode, b.operation_stage, b.operation_state)
            if (label === "overview") {
                shell.initialDark = b.setting_theme === "dark"
                shell.check(shell.find(shell.contentItem, "applicationLogo").status === Image.Ready, "embedded logo")
                console.log("Scale", Screen.devicePixelRatio, "theme", b.setting_theme)
                shell.check(!shell.allowed("restore_blobs") && !shell.allowed("restore_a7_1033") && !shell.allowed("sshrd_a12"), "unsafe action available")
                shell.check(!shell.allowed("tethered_downgrade"), "missing firmware")
                shell.check(b.device_model_name === "iPhone 11 Pro Max" && b.device_image_key === "iphone11promax_midnightgreen", "model mapping")
                shell.check(shell.find(shell.contentItem, "deviceImage").status === Image.Ready, "PNG")
            }
            if (label === "boot") shell.check(shell.find(shell.contentItem,"bootVersions").currentText === "15.1","boot choice")
            if (label === "downgrade") {
                const toggle = shell.find(shell.contentItem,"legacySwitch")
                shell.check(!toggle.checked,"default APFS")
                shell.check(toggle.enabled && toggle.activeFocusOnTab, "switch keyboard focus")
            }
            if (label === "switchOn" || label === "switchDisabled") {
                const toggle = shell.find(shell.contentItem, "legacySwitch")
                shell.check(toggle.checked && b.setting_legacy_apfs, "APFS binding")
                shell.check(toggle.enabled === (label === "switchOn"), "switch enabled state")
            }
            if (label === "consent" || label === "authorized") {
                const body = shell.confirmationPopup.contentItem
                const box = shell.find(body, "trustBackend")
                const accept = shell.find(body, "acceptConfirmation")
                shell.check(box.visible && box.activeFocusOnTab && !b.operation_active, "authorization")
                shell.check(box.checked === (label === "authorized") && accept.enabled === box.checked, "consent guard")
            }
            if (label === "bootDisconnected") {
                shell.check(!shell.find(shell.contentItem,"reviewBoot").enabled && shell.find(shell.contentItem,"bootVersions").count === 0, "disconnected boot")
            }
            if (label === "unknown" || label === "island" || label === "touch") {
                const key = {unknown:"", island:"iphone14pro_black", touch:"ipodtouch6_black"}[label]
                const img = shell.find(shell.contentItem, "deviceImage")
                shell.check(b.device_image_key === key && img.status === (key ? Image.Ready : Image.Null), "portrait or fallback")
                if (label === "island") shell.check(b.device_model_name === "iPhone 14 Pro", "visual-only label")
                if (label !== "touch") shell.check(!b.device_supported && !shell.allowed("tethered_boot"), "visual match cannot confer support")
            }
            if (label === "review") {
                shell.check(b.setting_backend_path === b.setting_ipsw_dir + "/backend" && b.backend_version === "v2.3.4", "test installation")
                shell.check(shell.allowed("tethered_boot"),shell.reason("tethered_boot"))
                shell.find(shell.contentItem, "reviewBoot").click()
                shell.check(shell.confirmationPopup.visible && !b.operation_active && b.boot_choice === "15.1", "boot review")
            }
            if (label === "firmware") shell.check(guide.headline === "Preparing firmware","firmware status")
            if (label === "dfuRequest") {
                shell.check(guide.dfu && guide.headline === "Waiting for DFU mode", "DFU request")
                shell.find(shell.Overlay.overlay,"guidedAction").click()
            }
            if (label === "missingRecovery") {
                shell.check(!shell.find(shell.Overlay.overlay,"guidedAction").enabled && b.recovery_issue.includes("ideviceenterrecovery"),"missing Recovery tool")
            }
            if (label === "guided") {
                shell.check(b.prompt_kind==="enter" && JSON.parse(b.stages_json).includes("Waiting for Recovery mode"),"stage history")
                b.send_operation_input("",false)
                shell.check(b.prompt_active,"premature Recovery response")
                const action = shell.find(shell.Overlay.overlay,"guidedAction")
                shell.check(action && action.visible && action.enabled,"Recovery dialog")
                action.click()
            }
            if (label === "wrongDevice") {
                b.refresh_device()
                b.send_operation_input("",false)
                shell.check(!guide.verified && !shell.find(shell.Overlay.overlay,"guidedAction").enabled && b.prompt_active, "wrong ECID in Recovery")
            }
            if (label === "recovery") {
                b.refresh_device()
                shell.check(b.device_mode === "Recovery" && shell.matchesPhone(shell.sessionPhone),"Recovery handoff")
                shell.find(shell.Overlay.overlay,"guidedAction").click()
            }
            if (label === "countdown") shell.check(shell.dfuGuideOpen && shell.dfuPopup.step===1, "guide not open")
            if (label === "hold") shell.check(shell.dfuPopup.step===2 && shell.dfuPopup.volume, "side and volume guide")
            if (label === "release") shell.check(shell.dfuPopup.step===3, "release cue")
            if (label === "detected") {
                b.refresh_device()
                shell.check(!shell.dfuGuideOpen && guide.waitingPwned && b.device_mode === "DFU" && shell.matchesPhone(shell.sessionPhone),"DFU handoff")
                shell.check(shell.find(shell.contentItem,"pwnedAssistant").visible && !b.pwned_confirmed, "Pwned DFU wait panel")
            }
            if (label === "disconnected") {
                b.device_connected = false
                b.device_mode = "Disconnected"
                const caption = shell.find(shell.contentItem, "sessionDeviceCaption")
                shell.check(caption.visible && caption.text.includes("iPhone 11 Pro Max") && caption.text.includes("iPhone12,5"), "session device identity")
                shell.check(guide.usb === "USB disconnected" && !shell.find(shell.contentItem, "verifyDevice").enabled, "lost USB")
            }
            if (label === "reconnected") {
                b.refresh_device()
                const verify = shell.find(shell.contentItem, "verifyDevice")
                shell.check(b.device_mode === "DFU" && !b.pwned_confirmed && verify.visible && verify.enabled,"USB marker cannot confirm the backend mode")
                verify.click()
            }
            if (label === "verified") shell.check(b.pwned_confirmed && guide.headline === "Pwned DFU detected","backend confirmation")
            if (label === "preparing") shell.check(guide.headline === "Preparing device","preparation")
            if (label === "sending") shell.check(guide.headline === "Booting device","boot transfer")
            if (label === "finalizing") shell.check(guide.headline === "Finalizing","finalizing")
            if (label === "exited") {
                shell.check(b.operation_state === "Backend exited normally" && guide.pendingBoot, "zero exit must wait for USB")
            }
            if (label === "confirmed") {
                shell.check(b.operation_state === "Completed" && b.boot_check === "confirmed","confirmed boot")
            }
            if (label === "rejected") shell.check(guide.failed && !b.pwned_confirmed, "missing confirmation")
            if (label === "cancel") {
                shell.find(shell.contentItem, "cancelSession").click()
                shell.check(shell.confirmationPopup.visible && b.operation_active, "stop confirmation")
                shell.find(shell.confirmationPopup.contentItem, "acceptConfirmation").click()
            }
            if (label === "cancelled") shell.check(guide.cancelled && !b.operation_active,"cancelled state")
            if (label === "operation") {
                shell.check(b.prompt_active && b.prompt_kind === "yesno", "missing prompt")
                shell.check(b.operation_progress === 42 && !b.operation_output.includes("\x1b"), "progress or ANSI")
                const follow = shell.find(shell.contentItem, "followLog")
                shell.check(follow.checked && follow.activeFocusOnTab, "log follow default")
                const viewport = shell.find(shell.contentItem, "logViewport")
                shell.check(viewport.contentHeight > viewport.height, "long transcript")
                follow.click()
                viewport.contentY = 0
                shell.check(!follow.checked && viewport.contentY === 0, "log follow off")
                follow.click()
                shell.check(follow.checked && viewport.atYEnd, "log follow on")
                const search = shell.find(shell.contentItem, "searchLog")
                const filter = shell.find(shell.contentItem, "logFilter")
                filter.currentIndex = 3
                search.text = "progress"
                shell.check(shell.find(shell.contentItem, "consoleText").text.includes("42%"), "console search")
            }
            if (["confirmed","cancelled","rejected"].includes(label)) {
                const title = shell.find(shell.contentItem, "progressHeadline")
                shell.check(guide.visible && title.visible && title.width > 0 && title.height > 0, "missing outcome panel")
                shell.check(title.text === guide.headline, "outcome heading")
            }
            if (label === "settings") {
                const header = shell.find(shell.contentItem, "headerTheme")
                const option = shell.find(shell.contentItem, "settingsTheme")
                shell.check(header.checked === !shell.initialDark && option.checked === header.checked, "header theme binding")
                option.click()
                shell.check(header.checked === shell.initialDark && b.setting_theme === (shell.initialDark ? "dark" : "light"), "settings theme binding")
                option.click()
                shell.check(header.checked !== shell.initialDark && option.checked === header.checked, "theme reset")
            }
            if (label === "credits") shell.check(shell.find(shell.contentItem, "settingsPage").atYEnd, "settings scrolling")
            const capture = ["consent","authorized"].includes(label) ? shell.confirmationPopup.contentItem
                : ["countdown","hold","release"].includes(label) ? shell.dfuPopup.contentItem
                : ["guided","wrongDevice","missingRecovery"].includes(label) ? shell.find(shell.Overlay.overlay,"guidedAction").parent
                : shell.find(shell.contentItem,"appContent")
            Qt.callLater(function() { capture.grabToImage(function(result){
                shell.check(result.saveToFile(label + ".png"), "capture")
                if (label === "operation") b.send_operation_input("n", false)
                if (label === "settings") {
                    b.export_logs(b.setting_ipsw_dir + "/export.log")
                }
                if (++shell.step >= shell.pages.length){
                    console.log("UI_SMOKE_OK")
                    Qt.quit()
                    return
                }
                const page = shell.pages[shell.step]
                if (page === "confirmed") {
                    b.refresh_device()
                    b.poll_state()
                }
                const inSession = shell.step >= shell.pages.indexOf("firmware") && shell.step < shell.pages.indexOf("settings")
                shell.currentPage = inSession ? "guided" : shell.step > shell.pages.indexOf("settings") ? "overview" : page
                if (page === "switchOn" || page === "switchDisabled" || label === "switchDisabled") {
                    const toggle = shell.find(shell.contentItem, "legacySwitch")
                    if (page !== "restore") shell.currentPage = "downgrade"
                    if (page === "switchOn") toggle.click()
                    if (page === "switchDisabled") toggle.enabled = false
                    if (label === "switchDisabled") {
                        toggle.enabled = true
                        toggle.click()
                        toggle.enabled = Qt.binding(function() {return !b.operation_active})
                        shell.check(!b.setting_legacy_apfs, "switch reset")
                    }
                }
                if (page === "consent" || page === "authorized") shell.currentPage = "boot"
                if (page === "authorized") shell.find(shell.confirmationPopup.contentItem,"trustBackend").click()
                if (page === "review") {
                    shell.confirmationPopup.close()
                    shell.currentPage = "boot"
                }
                if (page === "rejected" || page === "cancel") b.start_operation("tethered_boot")
                if (page === "ipsw") shell.dfuGuideOpen = true
                if (page === "downgrade") shell.dfuGuideOpen = false
                if (page === "restore") shell.find(shell.contentItem, "headerTheme").click()
                if (page === "credits") {
                    shell.currentPage = "settings"
                    const settings = shell.find(shell.contentItem, "settingsPage")
                    settings.contentY = settings.contentHeight - settings.height
                }
                if (page === "tools") {
                    b.change_accent("teal")
                    shell.openConfirm("interactive", "Test confirmation", "Test session", "Test")
                    shell.check(shell.confirmationPopup.visible && !b.operation_active, "confirmation guard")
                }
                if (page === "operation") {
                    shell.find(shell.confirmationPopup.contentItem,"acceptConfirmation").click()
                    shell.check(b.operation_active && shell.currentPage === "guided", "guided launch")
                    shell.currentPage = "operation"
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
                if (["touch","island","unknown"].includes(page)) b.refresh_device()
                if (page === "bootDisconnected" || page === "ramdiskDisconnected") {
                    shell.width = 800; shell.height = 560
                    shell.currentPage = page === "bootDisconnected" ? "boot" : "sshrd"
                    b.device_connected = false
                    b.device_image_key = ""
                }
                tick.restart()
            }) })
        }
    }
}
