; 简单热键测试 - 最小化验证脚本

; 清空之前的测试日志
FileWrite("", "/tmp/simple_hotkey_test.txt")

; 测试热键：Ctrl+T
^t::
FileAppend("SUCCESS: Ctrl+T hotkey triggered at " + A_TickCount() + "\n", "/tmp/simple_hotkey_test.txt")
return

; 测试热键：F2 (避免与系统冲突)
F2::
FileAppend("SUCCESS: F2 hotkey triggered at " + A_TickCount() + "\n", "/tmp/simple_hotkey_test.txt")
return

; 初始化消息
FileAppend("Hotkey test initialized. Press Ctrl+T or F2 to test.\n", "/tmp/simple_hotkey_test.txt")
