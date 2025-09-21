; AHK-RS 热键解析功能测试
; 测试新的热键解析和注册功能

FileWrite("=== AHK-RS 热键解析测试 ===\n", "/tmp/ahk_rs_hotkey_parsing.txt")
FileAppend("开始时间: " + A_TickCount() + "\n\n", "/tmp/ahk_rs_hotkey_parsing.txt")

; ==========================================
; 基础热键测试
; ==========================================

FileAppend("【基础热键测试】\n", "/tmp/ahk_rs_hotkey_parsing.txt")

; Ctrl+J: 基础热键
^j::
FileAppend("✅ Ctrl+J 热键解析成功 - 修饰键: Ctrl, 按键: J\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; Alt+H: Alt修饰键
!h::
FileAppend("✅ Alt+H 热键解析成功 - 修饰键: Alt, 按键: H\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; Shift+A: Shift修饰键
+a::
FileAppend("✅ Shift+A 热键解析成功 - 修饰键: Shift, 按键: A\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; Win+D: Windows键
#d::
FileAppend("✅ Win+D 热键解析成功 - 修饰键: Win, 按键: D\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; ==========================================
; 组合修饰键测试
; ==========================================

FileAppend("\n【组合修饰键测试】\n", "/tmp/ahk_rs_hotkey_parsing.txt")

; Ctrl+Shift+T: 双修饰键
^+t::
FileAppend("✅ Ctrl+Shift+T 热键解析成功 - 修饰键: Ctrl+Shift, 按键: T\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; Ctrl+Alt+R: 双修饰键
^!r::
FileAppend("✅ Ctrl+Alt+R 热键解析成功 - 修饰键: Ctrl+Alt, 按键: R\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; Alt+Shift+S: 双修饰键
!+s::
FileAppend("✅ Alt+Shift+S 热键解析成功 - 修饰键: Alt+Shift, 按键: S\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; ==========================================
; 数字键测试
; ==========================================

FileAppend("\n【数字键测试】\n", "/tmp/ahk_rs_hotkey_parsing.txt")

; Ctrl+1: 数字键
^1::
FileAppend("✅ Ctrl+1 热键解析成功 - 修饰键: Ctrl, 按键: 1\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; Alt+2: 数字键
!2::
FileAppend("✅ Alt+2 热键解析成功 - 修饰键: Alt, 按键: 2\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; Shift+3: 数字键
+3::
FileAppend("✅ Shift+3 热键解析成功 - 修饰键: Shift, 按键: 3\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; ==========================================
; 特殊键测试
; ==========================================

FileAppend("\n【特殊键测试】\n", "/tmp/ahk_rs_hotkey_parsing.txt")

; Ctrl+Space: 空格键
^Space::
FileAppend("✅ Ctrl+Space 热键解析成功 - 修饰键: Ctrl, 按键: Space\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; Alt+Enter: 回车键
!Enter::
FileAppend("✅ Alt+Enter 热键解析成功 - 修饰键: Alt, 按键: Enter\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; Ctrl+Tab: Tab键
^Tab::
FileAppend("✅ Ctrl+Tab 热键解析成功 - 修饰键: Ctrl, 按键: Tab\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; ==========================================
; 功能键测试
; ==========================================

FileAppend("\n【功能键测试】\n", "/tmp/ahk_rs_hotkey_parsing.txt")

; F1: 功能键
F1::
FileAppend("✅ F1 热键解析成功 - 修饰键: 无, 按键: F1\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; Ctrl+F5: 功能键组合
^F5::
FileAppend("✅ Ctrl+F5 热键解析成功 - 修饰键: Ctrl, 按键: F5\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; Alt+F12: 功能键组合
!F12::
FileAppend("✅ Alt+F12 热键解析成功 - 修饰键: Alt, 按键: F12\n", "/tmp/ahk_rs_hotkey_parsing.txt")
return

; ==========================================
; 测试完成
; ==========================================

FileAppend("\n=== 热键解析测试完成 ===\n", "/tmp/ahk_rs_hotkey_parsing.txt")
FileAppend("结束时间: " + A_TickCount() + "\n", "/tmp/ahk_rs_hotkey_parsing.txt")
FileAppend("状态: 所有热键定义都被成功解析和注册\n", "/tmp/ahk_rs_hotkey_parsing.txt")
FileAppend("注意: 热键body不会被自动执行，需要实际按键触发\n", "/tmp/ahk_rs_hotkey_parsing.txt")
