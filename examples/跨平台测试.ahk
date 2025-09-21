; AHK-RS 跨平台兼容性测试脚本
; 测试在不同平台上的功能一致性

; ==========================================
; 平台检测和基础信息
; ==========================================

; 获取系统时间戳作为平台标识
platform_timestamp := A_TickCount()

; 基础数学运算测试（所有平台应该一致）
math_test_1 := 10 + 5      ; 应该是 15
math_test_2 := 20 - 8      ; 应该是 12
math_test_3 := 6 * 7       ; 应该是 42
math_test_4 := 100 / 4     ; 应该是 25

; 浮点数运算测试
float_test_1 := 3.14 * 2   ; 应该是 6.28
float_test_2 := 10.5 / 2   ; 应该是 5.25

; 布尔运算测试
bool_test_1 := true
bool_test_2 := false
bool_test_3 := 1 > 0       ; 应该是 true
bool_test_4 := 5 < 3       ; 应该是 false

; ==========================================
; 字符串处理跨平台测试
; ==========================================

; 基础字符串操作
test_string := "Hello, Cross-Platform World!"
string_length := StrLen(test_string)
string_upper := StrUpper(test_string)
string_lower := StrLower(test_string)

; 子字符串操作
hello_part := SubStr(test_string, 1, 5)        ; "Hello"
world_part := SubStr(test_string, 20, 5)       ; "World"
platform_part := SubStr(test_string, 8, 14)   ; "Cross-Platform"

; 字符串查找
hello_pos := InStr(test_string, "Hello")       ; 应该是 1
world_pos := InStr(test_string, "World")       ; 应该是 20
missing_pos := InStr(test_string, "Missing")   ; 应该是 0

; 字符串清理
messy_string := "  Trim Test  "
clean_string := Trim(messy_string)

; ==========================================
; 数学函数跨平台测试
; ==========================================

; 绝对值测试
abs_positive := Abs(42)     ; 应该是 42
abs_negative := Abs(-42)    ; 应该是 42
abs_zero := Abs(0)          ; 应该是 0

; 取整函数测试
round_up := Round(3.7)      ; 应该是 4
round_down := Round(3.3)    ; 应该是 3
round_half := Round(3.5)    ; 应该是 4

floor_test := Floor(3.9)    ; 应该是 3
ceil_test := Ceil(3.1)      ; 应该是 4

; 平方根测试
sqrt_4 := Sqrt(4)           ; 应该是 2
sqrt_9 := Sqrt(9)           ; 应该是 3
sqrt_16 := Sqrt(16)         ; 应该是 4
sqrt_25 := Sqrt(25)         ; 应该是 5

; 随机数测试（范围测试）
random_1 := Random(1, 10)   ; 应该在 1-10 之间
random_2 := Random(1, 10)   ; 应该在 1-10 之间
random_3 := Random(1, 10)   ; 应该在 1-10 之间

; ==========================================
; 文件IO跨平台测试
; ==========================================

; 使用跨平台的临时目录路径
; 在不同平台上应该都能工作
temp_file := "/tmp/ahk_cross_platform_test.txt"

; 创建测试内容
test_content := "跨平台测试内容\n"
test_content := test_content + "时间戳: " + platform_timestamp + "\n"
test_content := test_content + "数学测试: " + math_test_1 + " + " + math_test_2 + " = " + (math_test_1 + math_test_2) + "\n"
test_content := test_content + "字符串长度: " + string_length + "\n"
test_content := test_content + "平方根测试: sqrt(16) = " + sqrt_16 + "\n"

; 文件写入测试
write_result := FileWrite(test_content, temp_file)

; 文件存在性测试
file_exists := FileExist(temp_file)

; 文件大小测试
file_size := FileGetSize(temp_file)

; 文件读取测试
read_content := FileRead(temp_file)

; 文件追加测试
append_content := "追加内容: " + StrUpper("cross platform") + "\n"
append_result := FileAppend(append_content, temp_file)

; 验证追加后的文件
final_content := FileRead(temp_file)
final_size := FileGetSize(temp_file)

; ==========================================
; 性能测试（跨平台对比）
; ==========================================

; 字符串操作性能测试
perf_start := A_TickCount()

string_perf_counter := 0
Loop, 100 {
    temp_str := StrUpper("performance test")
    temp_str := StrLower(temp_str)
    temp_str := Trim("  " + temp_str + "  ")
    string_perf_counter := string_perf_counter + 1
}

string_perf_time := A_TickCount() - perf_start

; 数学操作性能测试
math_perf_start := A_TickCount()

math_perf_sum := 0
math_perf_counter := 0
Loop, 100 {
    temp_val := Random(1, 100)
    temp_val := Abs(temp_val - 50)
    temp_val := Round(Sqrt(temp_val))
    math_perf_sum := math_perf_sum + temp_val
    math_perf_counter := math_perf_counter + 1
}

math_perf_time := A_TickCount() - math_perf_start
math_perf_avg := math_perf_sum / math_perf_counter

; 文件IO性能测试
io_perf_start := A_TickCount()

io_test_file := "/tmp/ahk_io_perf_test.txt"
io_perf_counter := 0
Loop, 10 {
    io_content := "IO性能测试 " + io_perf_counter + "\n"
    FileWrite(io_content, io_test_file)
    FileRead(io_test_file)
    io_perf_counter := io_perf_counter + 1
}

io_perf_time := A_TickCount() - io_perf_start

; ==========================================
; 窗口管理跨平台测试
; ==========================================

; 测试常见应用程序的窗口检测
; 这些应用在不同平台上可能有不同的名称
finder_test := WinExist("Finder")       ; macOS
explorer_test := WinExist("Explorer")   ; Windows
nautilus_test := WinExist("Nautilus")   ; Linux

terminal_test := WinExist("Terminal")   ; macOS/Linux
cmd_test := WinExist("cmd")             ; Windows
powershell_test := WinExist("PowerShell") ; Windows

browser_safari := WinExist("Safari")    ; macOS
browser_chrome := WinExist("Chrome")    ; 跨平台
browser_firefox := WinExist("Firefox")  ; 跨平台

; ==========================================
; 综合兼容性报告
; ==========================================

; 创建跨平台兼容性报告
compatibility_report := "=== AHK-RS 跨平台兼容性测试报告 ===\n\n"

; 基础功能测试结果
compatibility_report := compatibility_report + "【基础功能测试】\n"
compatibility_report := compatibility_report + "数学运算: " + math_test_1 + ", " + math_test_2 + ", " + math_test_3 + ", " + math_test_4 + "\n"
compatibility_report := compatibility_report + "浮点运算: " + Round(float_test_1 * 100) / 100 + ", " + float_test_2 + "\n"
compatibility_report := compatibility_report + "布尔运算: " + bool_test_1 + ", " + bool_test_2 + ", " + bool_test_3 + ", " + bool_test_4 + "\n\n"

; 字符串处理结果
compatibility_report := compatibility_report + "【字符串处理】\n"
compatibility_report := compatibility_report + "原始长度: " + string_length + "\n"
compatibility_report := compatibility_report + "子字符串: '" + hello_part + "', '" + world_part + "'\n"
compatibility_report := compatibility_report + "查找位置: " + hello_pos + ", " + world_pos + ", " + missing_pos + "\n"
compatibility_report := compatibility_report + "清理结果: '" + clean_string + "'\n\n"

; 数学函数结果
compatibility_report := compatibility_report + "【数学函数】\n"
compatibility_report := compatibility_report + "绝对值: " + abs_positive + ", " + abs_negative + ", " + abs_zero + "\n"
compatibility_report := compatibility_report + "取整: " + round_up + ", " + round_down + ", " + floor_test + ", " + ceil_test + "\n"
compatibility_report := compatibility_report + "平方根: " + sqrt_4 + ", " + sqrt_9 + ", " + sqrt_16 + ", " + sqrt_25 + "\n"
compatibility_report := compatibility_report + "随机数: " + random_1 + ", " + random_2 + ", " + random_3 + "\n\n"

; 文件IO结果
compatibility_report := compatibility_report + "【文件IO】\n"
compatibility_report := compatibility_report + "写入成功: " + write_result + "\n"
compatibility_report := compatibility_report + "文件存在: " + file_exists + "\n"
compatibility_report := compatibility_report + "文件大小: " + file_size + " -> " + final_size + " 字节\n"
compatibility_report := compatibility_report + "追加成功: " + append_result + "\n\n"

; 性能测试结果
compatibility_report := compatibility_report + "【性能测试】\n"
compatibility_report := compatibility_report + "字符串操作: " + string_perf_time + " 毫秒 (100次)\n"
compatibility_report := compatibility_report + "数学计算: " + math_perf_time + " 毫秒 (100次)\n"
compatibility_report := compatibility_report + "数学平均: " + Round(math_perf_avg) + "\n"
compatibility_report := compatibility_report + "文件IO: " + io_perf_time + " 毫秒 (10次)\n\n"

; 窗口管理结果
compatibility_report := compatibility_report + "【窗口管理】\n"
compatibility_report := compatibility_report + "文件管理器: Finder=" + finder_test + ", Explorer=" + explorer_test + ", Nautilus=" + nautilus_test + "\n"
compatibility_report := compatibility_report + "终端: Terminal=" + terminal_test + ", CMD=" + cmd_test + ", PowerShell=" + powershell_test + "\n"
compatibility_report := compatibility_report + "浏览器: Safari=" + browser_safari + ", Chrome=" + browser_chrome + ", Firefox=" + browser_firefox + "\n\n"

; 系统信息
compatibility_report := compatibility_report + "【系统信息】\n"
compatibility_report := compatibility_report + "测试时间戳: " + platform_timestamp + "\n"
compatibility_report := compatibility_report + "报告长度: " + StrLen(compatibility_report) + " 字符\n"

; 保存兼容性报告
report_file := "/tmp/ahk_rs_compatibility_report.txt"
report_success := FileWrite(compatibility_report, report_file)

; 清理测试文件
cleanup_temp := FileDelete(temp_file)
cleanup_io := FileDelete(io_test_file)

; 测试完成标志
test_completed := true
completion_time := A_TickCount()

; 使用以下命令查看测试结果：
; 1. ahk-rs repl 然后输入 vars
; 2. cat /tmp/ahk_rs_compatibility_report.txt
