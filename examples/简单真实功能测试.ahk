; 简单的真实功能测试脚本
; 测试基本的文件操作和字符串处理功能

; 创建测试文件
test_file := "/tmp/ahk_rs_simple_test.txt"
test_content := "AHK-RS 简单测试\n当前时间: " + A_TickCount() + "\n"

; 测试文件写入
write_result := FileWrite(test_content, test_file)
MsgBox("文件写入结果: " + write_result)

; 测试文件读取
if (FileExist(test_file)) {
    file_content := FileRead(test_file)
    file_size := FileGetSize(test_file)
    MsgBox("文件存在，大小: " + file_size + " 字节")
} else {
    MsgBox("文件不存在")
}

; 测试字符串处理
test_string := "Hello AHK-RS World"
string_length := StrLen(test_string)
upper_string := StrUpper(test_string)
MsgBox("字符串长度: " + string_length + ", 大写: " + upper_string)

; 测试数学计算
num1 := 10
num2 := 20
sum_result := num1 + num2
sqrt_result := Sqrt(sum_result)
MsgBox("计算结果: " + num1 + " + " + num2 + " = " + sum_result + ", 平方根: " + sqrt_result)

; 清理测试文件
FileDelete(test_file)
MsgBox("测试完成！")
