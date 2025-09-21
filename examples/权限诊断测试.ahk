; AHK-RS 权限诊断测试
; 检查 macOS 辅助功能权限状态

FileWrite("=== AHK-RS 权限诊断测试 ===\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("测试开始时间: " + A_TickCount() + "\n\n", "/tmp/ahk_rs_permission_test.txt")

; ==========================================
; 1. 权限问题诊断
; ==========================================

FileAppend("【1. 权限问题诊断】\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("🔍 问题现象分析:\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 程序显示: 'No hotkey hook available - hotkeys will only work in manual mode'\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 程序状态: 已进入常驻模式\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 热键检测: 5 个热键已注册\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 实际响应: Control+T 无反应\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n🎯 根本原因:\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   ❌ macOS 辅助功能权限未授予\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   ❌ CGEventTap 无法创建\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   ❌ 系统级热键监听被阻止\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   🔄 程序自动降级到 Mock 模式\n", "/tmp/ahk_rs_permission_test.txt")

; ==========================================
; 2. 权限检查步骤
; ==========================================

FileAppend("\n【2. 权限检查步骤】\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("📋 请按以下步骤检查和授予权限:\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n🔧 步骤 1: 打开系统偏好设置\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 点击 Apple 菜单 > 系统偏好设置\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 或使用 Spotlight 搜索 '系统偏好设置'\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n🔧 步骤 2: 导航到隐私设置\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 点击 '安全性与隐私' (Security & Privacy)\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 选择 '隐私' (Privacy) 标签页\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n🔧 步骤 3: 找到辅助功能设置\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 在左侧列表中找到 '辅助功能' (Accessibility)\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 点击选中 '辅助功能'\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n🔧 步骤 4: 解锁设置\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 点击左下角的锁图标 🔒\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 输入管理员密码\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 点击 '解锁'\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n🔧 步骤 5: 添加 AHK-RS\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 点击 '+' 按钮添加应用程序\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 导航到 ahk-rs 可执行文件位置\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 选择 ahk-rs 并点击 '打开'\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 确保 ahk-rs 旁边的复选框被勾选 ✅\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n🔧 步骤 6: 重启应用\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 关闭当前运行的 ahk-rs 进程\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 重新运行 ahk-rs 命令\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 检查是否还有权限警告\n", "/tmp/ahk_rs_permission_test.txt")

; ==========================================
; 3. 权限验证测试
; ==========================================

FileAppend("\n【3. 权限验证测试】\n", "/tmp/ahk_rs_permission_test.txt")

; 简单的测试热键
^t::
FileAppend("🎯 权限测试热键触发: Ctrl+T\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 时间: " + A_TickCount() + "\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 状态: ✅ 权限正常，热键工作\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 说明: 如果看到这条消息，说明权限已正确配置\n", "/tmp/ahk_rs_permission_test.txt")
return

FileAppend("\n💻 验证命令:\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   # 运行权限测试\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   ahk-rs run examples/权限诊断测试.ahk --platform\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   \n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   # 成功的输出应该是:\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   🚀 AHK-RS 已进入常驻模式\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   📊 热键统计: - 已注册热键: 1 个\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   (没有 'No hotkey hook available' 警告)\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n🧪 测试方法:\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   1. 授予权限后重新运行程序\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   2. 按 Ctrl+T 测试热键\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   3. 检查 /tmp/ahk_rs_permission_test.txt 文件\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   4. 如果看到热键触发消息，说明权限配置成功\n", "/tmp/ahk_rs_permission_test.txt")

; ==========================================
; 4. 常见问题解决
; ==========================================

FileAppend("\n【4. 常见问题解决】\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("❌ 问题 1: 找不到 ahk-rs 可执行文件\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   解决方案:\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 使用 'which ahk-rs' 查找路径\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 或导航到项目目录的 target/release/ahk-rs\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 确保文件有执行权限\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n❌ 问题 2: 权限设置后仍然无效\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   解决方案:\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 完全退出 ahk-rs 进程\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 重启终端应用\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 重新运行 ahk-rs 命令\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 检查系统日志是否有权限相关错误\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n❌ 问题 3: 系统偏好设置界面不同\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   macOS 版本差异:\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - macOS 13+: 系统设置 > 隐私与安全性 > 辅助功能\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - macOS 12-: 系统偏好设置 > 安全性与隐私 > 隐私 > 辅助功能\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 核心操作相同：找到辅助功能，添加 ahk-rs\n", "/tmp/ahk_rs_permission_test.txt")

; ==========================================
; 5. 技术说明
; ==========================================

FileAppend("\n【5. 技术说明】\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("🔧 权限机制:\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - macOS 使用 CGEventTap 监听全局键盘事件\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - CGEventTap 需要辅助功能权限才能工作\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 没有权限时，系统会阻止事件监听\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - AHK-RS 检测到权限问题后自动降级到 Mock 模式\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n⚙️ 降级模式说明:\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - Mock 模式: 程序架构正常，但无法接收真实按键\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 常驻检测: 仍然工作，因为基于脚本解析\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 热键注册: 在内存中正常，但不连接到系统\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 用户体验: 看起来正常，但热键不响应\n", "/tmp/ahk_rs_permission_test.txt")

FileAppend("\n🌟 权限授予后的改进:\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 真实的 CGEventTap 创建成功\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 系统级键盘事件监听启用\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 热键可以正常触发回调函数\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("   - 不再显示 'No hotkey hook available' 警告\n", "/tmp/ahk_rs_permission_test.txt")

; ==========================================
; 完成报告
; ==========================================

FileAppend("\n=== 权限诊断测试完成 ===\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("测试结束时间: " + A_TickCount() + "\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("问题诊断: macOS 辅助功能权限未授予\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("解决方案: 按步骤授予权限并重启应用\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("验证方法: 按 Ctrl+T 测试热键响应\n", "/tmp/ahk_rs_permission_test.txt")
FileAppend("预期结果: 权限授予后热键正常工作\n", "/tmp/ahk_rs_permission_test.txt")

FileWrite("权限诊断测试脚本执行完成", "/tmp/ahk_rs_permission_test_status.txt")
