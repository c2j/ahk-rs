; 热键回调测试 - 验证回调函数是否能被执行

; 清空测试日志
FileWrite("=== 热键回调测试开始 ===\n", "/tmp/callback_test.txt")
FileAppend("初始化时间: " + A_TickCount() + "\n", "/tmp/callback_test.txt")

; 测试热键：Ctrl+T
^t::
FileAppend("🎉 SUCCESS! Ctrl+T callback executed at " + A_TickCount() + "\n", "/tmp/callback_test.txt")
FileAppend("回调函数正常工作！\n", "/tmp/callback_test.txt")
return

; 初始化完成消息
FileAppend("热键回调测试初始化完成，等待热键触发...\n", "/tmp/callback_test.txt")
