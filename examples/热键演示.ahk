; AHK-RS 热键功能演示脚本
; 展示各种热键组合和功能

; ==========================================
; 基础热键演示
; ==========================================

; Ctrl+J: 发送问候语
^j::
Send("Hello from AHK-RS!")
FileAppend("热键 Ctrl+J 被触发: " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; Alt+H: 显示帮助信息
!h::
help_text := "AHK-RS 热键演示\n"
help_text := help_text + "Ctrl+J: 发送问候语\n"
help_text := help_text + "Alt+H: 显示此帮助\n"
help_text := help_text + "Ctrl+Shift+T: 时间戳\n"
help_text := help_text + "Win+D: 桌面操作\n"
FileWrite(help_text, "/tmp/ahk_rs_help.txt")
return

; Ctrl+Shift+T: 插入时间戳
^+t::
timestamp := "时间戳: " + A_TickCount()
Send(timestamp)
FileAppend("时间戳热键触发: " + timestamp + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; Win+D: 桌面相关操作（模拟）
#d::
FileAppend("Win+D 热键触发 - 桌面操作: " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; ==========================================
; 功能键热键演示
; ==========================================

; F1: 快速帮助
F1::
quick_help := "F1 快速帮助已触发"
FileAppend("F1 热键: " + quick_help + " - " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; F12: 开发者工具（模拟）
F12::
dev_info := "开发者模式激活"
FileAppend("F12 热键: " + dev_info + " - " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; ==========================================
; 组合修饰键演示
; ==========================================

; Ctrl+Alt+R: 重新加载脚本（模拟）
^!r::
reload_msg := "脚本重新加载请求"
FileAppend("Ctrl+Alt+R: " + reload_msg + " - " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; Ctrl+Shift+Esc: 任务管理器（模拟）
^+Escape::
task_mgr := "任务管理器热键触发"
FileAppend("Ctrl+Shift+Esc: " + task_mgr + " - " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; ==========================================
; 数字键热键演示
; ==========================================

; Ctrl+1: 快速操作1
^1::
action1 := "快速操作1执行"
FileAppend("Ctrl+1: " + action1 + " - " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; Ctrl+2: 快速操作2
^2::
action2 := "快速操作2执行"
FileAppend("Ctrl+2: " + action2 + " - " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; ==========================================
; 字母键热键演示
; ==========================================

; Ctrl+Q: 退出操作（模拟）
^q::
quit_msg := "退出操作触发"
FileAppend("Ctrl+Q: " + quit_msg + " - " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; Alt+Tab: 窗口切换（模拟）
!Tab::
switch_msg := "窗口切换热键"
FileAppend("Alt+Tab: " + switch_msg + " - " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; ==========================================
; 热键状态报告
; ==========================================

; Ctrl+Shift+R: 生成热键状态报告
^+r::
report := "=== AHK-RS 热键状态报告 ===\n"
report := report + "生成时间: " + A_TickCount() + "\n"
report := report + "已注册热键:\n"
report := report + "- Ctrl+J: 发送问候语\n"
report := report + "- Alt+H: 显示帮助\n"
report := report + "- Ctrl+Shift+T: 时间戳\n"
report := report + "- Win+D: 桌面操作\n"
report := report + "- F1: 快速帮助\n"
report := report + "- F12: 开发者工具\n"
report := report + "- Ctrl+Alt+R: 重新加载\n"
report := report + "- Ctrl+Shift+Esc: 任务管理器\n"
report := report + "- Ctrl+1/2: 快速操作\n"
report := report + "- Ctrl+Q: 退出操作\n"
report := report + "- Alt+Tab: 窗口切换\n"
report := report + "- Ctrl+Shift+R: 生成此报告\n"
report := report + "\n热键系统状态: 活跃\n"
report := report + "平台: macOS\n"

FileWrite(report, "/tmp/ahk_rs_hotkey_report.txt")
FileAppend("热键报告生成: " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; ==========================================
; 初始化消息
; ==========================================

; 脚本启动时的初始化
startup_msg := "AHK-RS 热键演示脚本已加载\n"
startup_msg := startup_msg + "启动时间: " + A_TickCount() + "\n"
startup_msg := startup_msg + "按 Alt+H 查看帮助\n"
startup_msg := startup_msg + "按 Ctrl+Shift+R 生成状态报告\n"

FileWrite(startup_msg, "/tmp/ahk_rs_hotkey_startup.txt")
