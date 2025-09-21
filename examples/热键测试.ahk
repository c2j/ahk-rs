; 简单热键测试

; 初始化消息
FileWrite("热键测试脚本开始执行\n", "/tmp/ahk_rs_hotkey_test.txt")

; Ctrl+J: 测试热键
^j::
FileAppend("Ctrl+J 热键被触发!\n", "/tmp/ahk_rs_hotkey_test.txt")
return

; 结束消息
FileAppend("热键定义完成\n", "/tmp/ahk_rs_hotkey_test.txt")
