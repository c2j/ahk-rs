; AHK-RS 高级功能演示脚本
; 展示窗口管理、文件IO和系统交互功能

; ==========================================
; 窗口管理功能演示
; ==========================================

; 检查窗口是否存在
finder_exists := WinExist("Finder")
terminal_exists := WinExist("Terminal")
safari_exists := WinExist("Safari")

; 获取窗口标题
finder_title := WinGetTitle("1")    ; 窗口ID 1
terminal_title := WinGetTitle("2")  ; 窗口ID 2
safari_title := WinGetTitle("3")    ; 窗口ID 3

; 获取窗口位置信息
finder_pos := WinGetPos("Finder")
terminal_pos := WinGetPos("Terminal")

; 激活窗口（模拟）
activate_result := WinActivate("Terminal")

; 移动窗口（模拟）
move_result := WinMove("Safari", 100, 200, 1000, 800)

; ==========================================
; 文件IO功能演示
; ==========================================

; 定义测试文件路径
test_file := "/tmp/ahk_rs_demo.txt"
log_file := "/tmp/ahk_rs_log.txt"

; 创建测试内容
demo_content := "AHK-RS 文件操作演示\n"
demo_content := demo_content + "时间戳: " + A_TickCount() + "\n"
demo_content := demo_content + "随机数: " + Random(1, 100) + "\n"

; 写入文件
write_success := FileWrite(demo_content, test_file)

; 检查文件是否存在
file_exists := FileExist(test_file)

; 获取文件大小
file_size := FileGetSize(test_file)

; 读取文件内容
file_content := FileRead(test_file)

; 追加内容到文件
append_content := "追加的内容: " + StrUpper("hello world") + "\n"
append_success := FileAppend(append_content, test_file)

; 再次读取文件验证追加
updated_content := FileRead(test_file)
updated_size := FileGetSize(test_file)

; ==========================================
; 字符串处理与文件结合
; ==========================================

; 处理文件内容
content_length := StrLen(updated_content)
first_line := SubStr(updated_content, 1, InStr(updated_content, "\n") - 1)
upper_first_line := StrUpper(first_line)

; 创建日志条目
log_entry := "=== AHK-RS 运行日志 ===\n"
log_entry := log_entry + "运行时间: " + A_TickCount() + "\n"
log_entry := log_entry + "文件大小: " + file_size + " 字节\n"
log_entry := log_entry + "内容长度: " + content_length + " 字符\n"
log_entry := log_entry + "首行内容: " + first_line + "\n"
log_entry := log_entry + "首行大写: " + upper_first_line + "\n"

; 写入日志文件
log_success := FileWrite(log_entry, log_file)

; ==========================================
; 数学计算与文件统计
; ==========================================

; 计算文件相关统计
total_files := 2  ; 我们创建了2个文件
avg_file_size := (file_size + FileGetSize(log_file)) / total_files
rounded_avg := Round(avg_file_size)

; 计算一些数学值
pi_approx := 3.14159
circle_area := pi_approx * 5 * 5  ; 半径为5的圆面积
sqrt_area := Sqrt(circle_area)
floor_sqrt := Floor(sqrt_area)
ceil_sqrt := Ceil(sqrt_area)

; 生成随机统计
random_count := 10
random_sum := 0
counter := 1

Loop, 10 {
    random_val := Random(1, 100)
    random_sum := random_sum + random_val
    counter := counter + 1
}

random_avg := random_sum / random_count
random_avg_rounded := Round(random_avg)

; ==========================================
; 系统信息收集
; ==========================================

; 收集系统信息
start_time := A_TickCount()

; 模拟一些系统操作
Sleep(100)  ; 延时100毫秒

; 检查一些常见应用
apps_status := ""
if WinExist("Finder") {
    apps_status := apps_status + "Finder: 运行中\n"
} else {
    apps_status := apps_status + "Finder: 未运行\n"
}

if WinExist("Terminal") {
    apps_status := apps_status + "Terminal: 运行中\n"
} else {
    apps_status := apps_status + "Terminal: 未运行\n"
}

if WinExist("Safari") {
    apps_status := apps_status + "Safari: 运行中\n"
} else {
    apps_status := apps_status + "Safari: 未运行\n"
}

end_time := A_TickCount()
execution_time := end_time - start_time

; ==========================================
; 生成综合报告
; ==========================================

; 创建综合报告
report := "=== AHK-RS 功能演示报告 ===\n\n"

; 窗口管理部分
report := report + "【窗口管理】\n"
report := report + "Finder 存在: " + finder_exists + "\n"
report := report + "Terminal 存在: " + terminal_exists + "\n"
report := report + "Safari 存在: " + safari_exists + "\n"
report := report + "Finder 标题: " + finder_title + "\n"
report := report + "Terminal 标题: " + terminal_title + "\n"
report := report + "Finder 位置: " + finder_pos + "\n\n"

; 文件操作部分
report := report + "【文件操作】\n"
report := report + "文件写入成功: " + write_success + "\n"
report := report + "文件存在: " + file_exists + "\n"
report := report + "文件大小: " + file_size + " 字节\n"
report := report + "追加成功: " + append_success + "\n"
report := report + "更新后大小: " + updated_size + " 字节\n\n"

; 数学计算部分
report := report + "【数学计算】\n"
report := report + "平均文件大小: " + rounded_avg + " 字节\n"
report := report + "圆形面积: " + Round(circle_area) + "\n"
report := report + "面积平方根: " + floor_sqrt + " - " + ceil_sqrt + "\n"
report := report + "随机数平均: " + random_avg_rounded + "\n\n"

; 系统信息部分
report := report + "【系统信息】\n"
report := report + "执行时间: " + execution_time + " 毫秒\n"
report := report + "应用状态:\n" + apps_status + "\n"

; 字符串处理部分
report := report + "【字符串处理】\n"
report := report + "报告长度: " + StrLen(report) + " 字符\n"
report := report + "首行大写: " + StrUpper(SubStr(report, 1, 20)) + "...\n"

; 保存最终报告
report_file := "/tmp/ahk_rs_report.txt"
final_success := FileWrite(report, report_file)

; 清理临时文件（可选）
; cleanup1 := FileDelete(test_file)
; cleanup2 := FileDelete(log_file)

; 所有变量都已设置完成
; 使用以下命令查看结果：
; 1. ahk-rs repl 然后输入 vars
; 2. cat /tmp/ahk_rs_report.txt
; 3. cat /tmp/ahk_rs_demo.txt
; 4. cat /tmp/ahk_rs_log.txt
