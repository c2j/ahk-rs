; 进程检测测试脚本

; 只测试一个应用
finder_exists := WinExist("Finder")

report := "=== 进程检测测试 ===\n"
report := report + "Finder 存在: " + finder_exists + "\n"

if (finder_exists) {
    finder_title := WinGetTitle("Finder")
    report := report + "Finder 标题: " + finder_title + "\n"
}

; 写入报告
FileWrite(report, "/tmp/process_test.txt")
MsgBox("进程检测测试完成")
