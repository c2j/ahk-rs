; 真实热键测试 - 验证是否能捕获真实按键

; 清空测试日志
FileWrite("=== 真实热键测试开始 ===\n", "/tmp/real_hotkey_test.txt")
FileAppend("测试时间: " + A_TickCount() + "\n", "/tmp/real_hotkey_test.txt")
FileAppend("说明: 如果能看到热键触发消息，说明真实热键工作\n", "/tmp/real_hotkey_test.txt")
FileAppend("如果只有初始化消息，说明只是架构工作\n\n", "/tmp/real_hotkey_test.txt")

; 测试热键：Alt+H (避免与系统冲突)
!h::
FileAppend("🎉 真实热键触发成功！Alt+H 被按下\n", "/tmp/real_hotkey_test.txt")
FileAppend("触发时间: " + A_TickCount() + "\n", "/tmp/real_hotkey_test.txt")
FileAppend("这证明系统级热键监听正常工作！\n", "/tmp/real_hotkey_test.txt")
return

; 测试热键：Ctrl+Shift+T (组合键测试)
^+t::
FileAppend("🎉 组合热键触发成功！Ctrl+Shift+T 被按下\n", "/tmp/real_hotkey_test.txt")
FileAppend("触发时间: " + A_TickCount() + "\n", "/tmp/real_hotkey_test.txt")
FileAppend("组合键监听正常工作！\n", "/tmp/real_hotkey_test.txt")
return

; 测试热键：F3 (功能键测试)
F3::
FileAppend("🎉 功能键触发成功！F3 被按下\n", "/tmp/real_hotkey_test.txt")
FileAppend("触发时间: " + A_TickCount() + "\n", "/tmp/real_hotkey_test.txt")
FileAppend("功能键监听正常工作！\n", "/tmp/real_hotkey_test.txt")
return

; 初始化完成
FileAppend("真实热键测试初始化完成\n", "/tmp/real_hotkey_test.txt")
FileAppend("已注册热键:\n", "/tmp/real_hotkey_test.txt")
FileAppend("  - Alt+H\n", "/tmp/real_hotkey_test.txt")
FileAppend("  - Ctrl+Shift+T\n", "/tmp/real_hotkey_test.txt")
FileAppend("  - F3\n", "/tmp/real_hotkey_test.txt")
FileAppend("\n请在任何应用中按下这些热键进行测试...\n", "/tmp/real_hotkey_test.txt")
