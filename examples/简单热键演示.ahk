; AHK-RS 简单热键功能演示脚本
; 展示基础热键组合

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
FileWrite(help_text, "/tmp/ahk_rs_help.txt")
return

; Ctrl+Shift+T: 插入时间戳
^+t::
timestamp := "时间戳: " + A_TickCount()
Send(timestamp)
FileAppend("时间戳热键触发: " + timestamp + "\n", "/tmp/ahk_rs_hotkey_log.txt")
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
report := report + "- Ctrl+1/2: 快速操作\n"
report := report + "- Ctrl+Q: 退出操作\n"
report := report + "- Ctrl+Shift+R: 生成此报告\n"
report := report + "\n热键系统状态: 解析完成\n"
report := report + "平台: macOS\n"

FileWrite(report, "/tmp/ahk_rs_hotkey_report.txt")
FileAppend("热键报告生成: " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_log.txt")
return

; ==========================================
; 初始化消息
; ==========================================

; 脚本启动时的初始化
startup_msg := "AHK-RS 简单热键演示脚本已加载\n"
startup_msg := startup_msg + "启动时间: " + A_TickCount() + "\n"
startup_msg := startup_msg + "按 Alt+H 查看帮助\n"
startup_msg := startup_msg + "按 Ctrl+Shift+R 生成状态报告\n"

FileWrite(startup_msg, "/tmp/ahk_rs_hotkey_startup.txt")
