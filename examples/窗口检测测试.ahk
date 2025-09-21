; 窗口检测测试脚本
; 测试真实的窗口检测功能

; 测试常见应用程序的窗口检测
test_apps := ["Finder", "Terminal", "Safari", "Chrome", "VSCode", "Xcode"]

report := "=== 窗口检测测试报告 ===\n\n"

for i, app_name in test_apps {
    ; 检查窗口是否存在
    window_exists := WinExist(app_name)
    
    if (window_exists) {
        ; 获取窗口标题
        window_title := WinGetTitle(app_name)
        ; 获取窗口位置
        window_pos := WinGetPos(app_name)
        
        report := report + "✅ " + app_name + ": 存在\n"
        report := report + "   标题: " + window_title + "\n"
        report := report + "   位置: " + window_pos + "\n\n"
    } else {
        report := report + "❌ " + app_name + ": 不存在\n\n"
    }
}

; 写入测试报告
test_report_file := "/tmp/ahk_rs_window_test.txt"
FileWrite(report, test_report_file)

; 显示报告
MsgBox("窗口检测测试完成！\n报告已保存到: " + test_report_file)
