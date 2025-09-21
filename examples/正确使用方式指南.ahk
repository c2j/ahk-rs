; AHK-RS 正确使用方式指南
; 解决"运行直接就退出"的问题

FileWrite("=== AHK-RS 正确使用方式指南 ===\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("指南创建时间: " + A_TickCount() + "\n\n", "/tmp/ahk_rs_usage_guide.txt")

; ==========================================
; 1. 问题诊断
; ==========================================

FileAppend("【1. 问题诊断】\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("❌ 问题现象: 运行直接就退出\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("🔍 问题原因: 没有启用平台支持\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("\n📋 错误命令:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ahk-rs run examples/系统级热键完整演示.ahk\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ↑ 缺少 --platform 参数\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("\n⚠️ 基础模式限制:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 只有语法解析和虚拟机执行\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 热键定义被忽略（不注册到系统）\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 脚本执行完成后立即退出\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 无法监听系统热键事件\n", "/tmp/ahk_rs_usage_guide.txt")

; ==========================================
; 2. 正确使用方式
; ==========================================

FileAppend("\n【2. 正确使用方式】\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("✅ 方案一: 平台模式 (推荐)\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ahk-rs run script.ahk --platform\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   特点:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 启用完整平台支持\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 自动检测热键并常驻\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 支持热键、窗口管理、鼠标等功能\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("\n✅ 方案二: 自动常驻模式\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ahk-rs run script.ahk --platform --daemon\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   特点:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 强制进入常驻模式\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 即使没有热键也保持运行\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 适合调试和测试\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("\n✅ 方案三: 专用常驻命令\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ahk-rs daemon script.ahk\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   特点:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 专门的常驻模式命令\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 自动启用平台支持\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 语义更清晰\n", "/tmp/ahk_rs_usage_guide.txt")

; ==========================================
; 3. 模式详细对比
; ==========================================

FileAppend("\n【3. 模式详细对比】\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("📊 功能对比表:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ┌─────────────┬─────────────┬─────────────┬─────────────┐\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   │    功能     │  基础模式   │  平台模式   │  常驻模式   │\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ├─────────────┼─────────────┼─────────────┼─────────────┤\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   │ 语法解析    │     ✅      │     ✅      │     ✅      │\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   │ 脚本执行    │     ✅      │     ✅      │     ✅      │\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   │ 热键支持    │     ❌      │     ✅      │     ✅      │\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   │ 自动常驻    │     ❌      │     ✅      │     ✅      │\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   │ 窗口管理    │     ❌      │     ✅      │     ✅      │\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   │ 鼠标控制    │     ❌      │     ✅      │     ✅      │\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   └─────────────┴─────────────┴─────────────┴─────────────┘\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("\n🎯 使用场景:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   基础模式: 语法测试、简单计算、变量操作\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   平台模式: 热键脚本、窗口自动化、完整功能\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   常驻模式: 系统服务、后台监控、调试测试\n", "/tmp/ahk_rs_usage_guide.txt")

; ==========================================
; 4. 实际演示
; ==========================================

FileAppend("\n【4. 实际演示】\n", "/tmp/ahk_rs_usage_guide.txt")

; 定义一个测试热键
^j::
FileAppend("🎯 热键触发演示: Ctrl+J\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 时间: " + A_TickCount() + "\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 状态: 正确使用方式指南热键工作正常\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 模式: 平台模式 + 自动常驻\n", "/tmp/ahk_rs_usage_guide.txt")
return

FileAppend("\n💻 正确命令演示:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   # 这个脚本包含热键，需要使用平台模式\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ahk-rs run 正确使用方式指南.ahk --platform\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   # 预期输出:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   🚀 AHK-RS 已进入常驻模式\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   📊 热键统计:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("      - 已注册热键: 1 个\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("      - ^j\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   💡 提示:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("      - 热键将持续工作直到程序退出\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("      - 按 Ctrl+C 退出程序\n", "/tmp/ahk_rs_usage_guide.txt")

; ==========================================
; 5. 常见错误和解决方案
; ==========================================

FileAppend("\n【5. 常见错误和解决方案】\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("❌ 错误 1: 程序立即退出\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   原因: 使用基础模式运行热键脚本\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   解决: 添加 --platform 参数\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   错误命令: ahk-rs run script.ahk\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   正确命令: ahk-rs run script.ahk --platform\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("\n❌ 错误 2: 热键不响应\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   原因: 没有启用平台支持或权限不足\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   解决: 确保使用 --platform 并检查系统权限\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   检查: 查看是否有 'No hotkey hook available' 警告\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   权限: macOS 需要辅助功能权限\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("\n❌ 错误 3: 找不到脚本文件\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   原因: 路径错误或文件不存在\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   解决: 检查文件路径和扩展名\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   检查: ls examples/ 查看可用文件\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   注意: 确保 .ahk 扩展名正确\n", "/tmp/ahk_rs_usage_guide.txt")

; ==========================================
; 6. 最佳实践
; ==========================================

FileAppend("\n【6. 最佳实践】\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("🌟 推荐工作流:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   1. 开发阶段: 使用基础模式测试语法\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("      ahk-rs check script.ahk\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   2. 测试阶段: 使用平台模式测试功能\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("      ahk-rs run script.ahk --platform\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   3. 生产阶段: 使用常驻模式部署\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("      ahk-rs daemon script.ahk\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("\n💡 调试技巧:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 使用 RUST_LOG=info 查看详细日志\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 使用 --daemon 强制常驻进行调试\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 检查 /tmp/ 目录下的日志文件\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   - 使用 ahk-rs info 检查平台支持状态\n", "/tmp/ahk_rs_usage_guide.txt")

; ==========================================
; 7. 快速参考
; ==========================================

FileAppend("\n【7. 快速参考】\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("📋 常用命令:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   # 检查语法\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ahk-rs check script.ahk\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   # 运行热键脚本 (推荐)\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ahk-rs run script.ahk --platform\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   # 强制常驻模式\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ahk-rs daemon script.ahk\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   # 查看平台信息\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ahk-rs info\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   \n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   # 交互模式\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   ahk-rs repl\n", "/tmp/ahk_rs_usage_guide.txt")

FileAppend("\n🔧 参数说明:\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   --platform    启用平台支持 (热键、窗口等)\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   --daemon      强制常驻模式\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   --no-daemon   禁用自动常驻\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   --verbose     详细日志\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("   --debug       调试日志\n", "/tmp/ahk_rs_usage_guide.txt")

; ==========================================
; 完成报告
; ==========================================

FileAppend("\n=== 正确使用方式指南完成 ===\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("指南完成时间: " + A_TickCount() + "\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("核心要点: 热键脚本必须使用 --platform 参数\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("推荐命令: ahk-rs run script.ahk --platform\n", "/tmp/ahk_rs_usage_guide.txt")
FileAppend("问题解决: 程序不再立即退出，正确进入常驻模式\n", "/tmp/ahk_rs_usage_guide.txt")

FileWrite("正确使用方式指南创建完成", "/tmp/ahk_rs_usage_guide_status.txt")
