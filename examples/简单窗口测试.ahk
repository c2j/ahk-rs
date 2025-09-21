; 简单窗口检测测试脚本

report := "=== 窗口检测测试报告 ===\n\n"

; 测试 Finder
finder_exists := WinExist("Finder")
if (finder_exists) {
    finder_title := WinGetTitle("Finder")
    finder_pos := WinGetPos("Finder")
    report := report + "✅ Finder: 存在\n"
    report := report + "   标题: " + finder_title + "\n"
    report := report + "   位置: " + finder_pos + "\n\n"
} else {
    report := report + "❌ Finder: 不存在\n\n"
}

; 测试 Terminal
terminal_exists := WinExist("Terminal")
if (terminal_exists) {
    terminal_title := WinGetTitle("Terminal")
    terminal_pos := WinGetPos("Terminal")
    report := report + "✅ Terminal: 存在\n"
    report := report + "   标题: " + terminal_title + "\n"
    report := report + "   位置: " + terminal_pos + "\n\n"
} else {
    report := report + "❌ Terminal: 不存在\n\n"
}

; 测试 Safari
safari_exists := WinExist("Safari")
if (safari_exists) {
    safari_title := WinGetTitle("Safari")
    safari_pos := WinGetPos("Safari")
    report := report + "✅ Safari: 存在\n"
    report := report + "   标题: " + safari_title + "\n"
    report := report + "   位置: " + safari_pos + "\n\n"
} else {
    report := report + "❌ Safari: 不存在\n\n"
}

; 测试 Chrome
chrome_exists := WinExist("Chrome")
if (chrome_exists) {
    chrome_title := WinGetTitle("Chrome")
    chrome_pos := WinGetPos("Chrome")
    report := report + "✅ Chrome: 存在\n"
    report := report + "   标题: " + chrome_title + "\n"
    report := report + "   位置: " + chrome_pos + "\n\n"
} else {
    report := report + "❌ Chrome: 不存在\n\n"
}

; 写入测试报告
test_report_file := "/tmp/ahk_rs_window_test.txt"
FileWrite(report, test_report_file)

MsgBox("窗口检测测试完成！")
