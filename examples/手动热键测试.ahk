; 手动热键测试 - 验证热键回调机制

; 清空测试日志
FileWrite("=== 手动热键测试开始 ===\n", "/tmp/manual_hotkey_test.txt")
FileAppend("初始化时间: " + A_TickCount() + "\n", "/tmp/manual_hotkey_test.txt")

; 测试热键：Ctrl+T
^t::
FileAppend("🎉 SUCCESS! Ctrl+T 热键回调被执行！\n", "/tmp/manual_hotkey_test.txt")
FileAppend("执行时间: " + A_TickCount() + "\n", "/tmp/manual_hotkey_test.txt")
FileAppend("回调机制工作正常！\n", "/tmp/manual_hotkey_test.txt")
return

; 测试热键：F2
F2::
FileAppend("🎉 SUCCESS! F2 热键回调被执行！\n", "/tmp/manual_hotkey_test.txt")
FileAppend("执行时间: " + A_TickCount() + "\n", "/tmp/manual_hotkey_test.txt")
FileAppend("F2 热键正常工作！\n", "/tmp/manual_hotkey_test.txt")
return

; 初始化完成
FileAppend("手动热键测试初始化完成\n", "/tmp/manual_hotkey_test.txt")
FileAppend("热键已注册，等待触发...\n", "/tmp/manual_hotkey_test.txt")
