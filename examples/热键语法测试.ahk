; AHK-RS 热键语法测试
; 测试各种热键语法的解析能力

FileWrite("开始热键语法测试\n", "/tmp/ahk_rs_syntax_test.txt")

; ==========================================
; 基础修饰键测试
; ==========================================

; Ctrl 键 (^)
^a::
FileAppend("Ctrl+A 语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

^b::
FileAppend("Ctrl+B 语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

; Alt 键 (!)
!a::
FileAppend("Alt+A 语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

!b::
FileAppend("Alt+B 语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

; Shift 键 (+)
+a::
FileAppend("Shift+A 语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

; Win 键 (#)
#a::
FileAppend("Win+A 语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

; ==========================================
; 组合修饰键测试
; ==========================================

; Ctrl+Shift
^+a::
FileAppend("Ctrl+Shift+A 语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

; Ctrl+Alt
^!a::
FileAppend("Ctrl+Alt+A 语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

; Alt+Shift
!+a::
FileAppend("Alt+Shift+A 语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

; ==========================================
; 数字键测试
; ==========================================

^1::
FileAppend("Ctrl+1 数字键语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

^2::
FileAppend("Ctrl+2 数字键语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

!3::
FileAppend("Alt+3 数字键语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

; ==========================================
; 特殊字符键测试
; ==========================================

; 注意：某些特殊键可能需要特殊处理
^Space::
FileAppend("Ctrl+Space 空格键语法解析成功\n", "/tmp/ahk_rs_syntax_test.txt")
return

; ==========================================
; 测试完成
; ==========================================

FileAppend("热键语法测试完成 - 所有定义都被成功解析\n", "/tmp/ahk_rs_syntax_test.txt")
FileAppend("测试时间: " + A_TickCount() + "\n", "/tmp/ahk_rs_syntax_test.txt")
