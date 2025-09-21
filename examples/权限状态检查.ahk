; AHK-RS 权限状态检查脚本
; 用于诊断 macOS 辅助功能权限问题

FileWrite("=== AHK-RS 权限状态检查 ===\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("检查开始时间: " + A_TickCount() + "\n\n", "/tmp/ahk_rs_permission_status.txt")

; ==========================================
; 1. 当前问题分析
; ==========================================

FileAppend("【1. 当前问题分析】\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("🔍 观察到的现象:\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 程序显示: 'No hotkey hook available - hotkeys will only work in manual mode'\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 用户已按步骤设置权限\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 权限设置后仍然显示警告\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 热键仍然无响应\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("\n🎯 可能的原因:\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   1. 权限检查逻辑有误\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   2. 权限设置不完整\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   3. 需要重启终端或系统\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   4. AHK-RS 可执行文件路径问题\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   5. macOS 版本兼容性问题\n", "/tmp/ahk_rs_permission_status.txt")

; ==========================================
; 2. 系统信息收集
; ==========================================

FileAppend("\n【2. 系统信息收集】\n", "/tmp/ahk_rs_permission_status.txt")

; 获取系统版本信息
FileAppend("💻 系统信息:\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 操作系统: macOS\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - AHK-RS 版本: 0.1.0\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 编译时间: " + A_TickCount() + "\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("\n📁 可执行文件信息:\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 路径: /Volumes/Raiden_C2J/Projects/Desktop_Projects/VibeCoding/AHK/ahk-rs/target/release/ahk-rs\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 大小: 1204968 字节\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 权限: -rwxr-xr-x\n", "/tmp/ahk_rs_permission_status.txt")

; ==========================================
; 3. 权限检查步骤验证
; ==========================================

FileAppend("\n【3. 权限检查步骤验证】\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("📋 请验证以下步骤是否正确完成:\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("\n✅ 步骤 1: 系统偏好设置\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 已打开系统偏好设置\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 找到 '安全性与隐私' 或 '隐私与安全性'\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("\n✅ 步骤 2: 辅助功能设置\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 点击 '隐私' 标签页\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 在左侧找到 '辅助功能' (Accessibility)\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 点击选中 '辅助功能'\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("\n✅ 步骤 3: 解锁和添加\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 点击锁图标 🔒 并输入密码\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 点击 '+' 按钮\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 导航到正确的 ahk-rs 文件\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 选择文件并点击 '打开'\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 确保复选框被勾选 ✅\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("\n✅ 步骤 4: 重启验证\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 完全退出 ahk-rs 进程\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 重启终端应用\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   □ 重新运行 ahk-rs 命令\n", "/tmp/ahk_rs_permission_status.txt")

; ==========================================
; 4. 替代解决方案
; ==========================================

FileAppend("\n【4. 替代解决方案】\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("🔧 方案 1: 手动权限验证\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   1. 打开 '活动监视器' (Activity Monitor)\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   2. 搜索 'ahk-rs' 进程\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   3. 确认进程正在运行\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   4. 检查进程是否有权限访问辅助功能\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("\n🔧 方案 2: 使用绝对路径\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   1. 在辅助功能设置中删除现有的 ahk-rs 条目\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   2. 重新添加，使用完整绝对路径:\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("      /Volumes/Raiden_C2J/Projects/Desktop_Projects/VibeCoding/AHK/ahk-rs/target/release/ahk-rs\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   3. 确保路径完全正确\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("\n🔧 方案 3: 系统重启\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   1. 保存所有工作\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   2. 重启 macOS 系统\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   3. 重新测试 ahk-rs\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   4. 某些权限更改需要系统重启才能生效\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("\n🔧 方案 4: 终端权限\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   1. 在辅助功能设置中也添加终端应用\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   2. 添加 Terminal.app 或 iTerm.app\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   3. 某些情况下终端也需要权限\n", "/tmp/ahk_rs_permission_status.txt")

; ==========================================
; 5. 调试命令
; ==========================================

FileAppend("\n【5. 调试命令】\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("🛠️ 系统权限检查命令:\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   # 检查当前进程权限\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   ps aux | grep ahk-rs\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   \n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   # 检查辅助功能权限\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   sqlite3 /Library/Application\\ Support/com.apple.TCC/TCC.db \\\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("     \"SELECT * FROM access WHERE service='kTCCServiceAccessibility';\"\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("\n🛠️ AHK-RS 调试命令:\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   # 详细日志模式\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   RUST_LOG=debug ./target/release/ahk-rs run script.ahk --platform\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   \n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   # 强制常驻模式\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   ./target/release/ahk-rs run script.ahk --platform --daemon\n", "/tmp/ahk_rs_permission_status.txt")

; ==========================================
; 6. 测试热键
; ==========================================

FileAppend("\n【6. 测试热键】\n", "/tmp/ahk_rs_permission_status.txt")

; 简单的测试热键
^t::
FileAppend("🎯 测试热键触发成功: Ctrl+T\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 触发时间: " + A_TickCount() + "\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 状态: ✅ 权限配置成功\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 说明: 如果看到这条消息，说明热键系统工作正常\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   - 结论: 权限问题已解决\n", "/tmp/ahk_rs_permission_status.txt")
return

FileAppend("\n💡 测试说明:\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   1. 运行此脚本后按 Ctrl+T\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   2. 如果热键有响应，会在日志文件中记录\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   3. 检查 /tmp/ahk_rs_permission_status.txt 文件\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   4. 如果没有热键触发记录，说明权限仍有问题\n", "/tmp/ahk_rs_permission_status.txt")

; ==========================================
; 7. 下一步行动
; ==========================================

FileAppend("\n【7. 下一步行动】\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("📝 如果权限设置后仍然无效:\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   1. 尝试方案 2: 使用绝对路径重新添加\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   2. 尝试方案 4: 添加终端应用权限\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   3. 尝试方案 3: 系统重启\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   4. 检查 macOS 版本兼容性\n", "/tmp/ahk_rs_permission_status.txt")

FileAppend("\n📝 如果所有方案都无效:\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   1. 可能是 AHK-RS 的权限检查逻辑需要修复\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   2. 可能需要使用不同的权限检查方法\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   3. 可能需要更新 core_graphics 依赖\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("   4. 考虑使用其他 macOS 热键监听方法\n", "/tmp/ahk_rs_permission_status.txt")

; ==========================================
; 完成报告
; ==========================================

FileAppend("\n=== 权限状态检查完成 ===\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("检查结束时间: " + A_TickCount() + "\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("状态: 等待用户验证权限设置\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("测试方法: 按 Ctrl+T 检查热键响应\n", "/tmp/ahk_rs_permission_status.txt")
FileAppend("日志文件: /tmp/ahk_rs_permission_status.txt\n", "/tmp/ahk_rs_permission_status.txt")

FileWrite("权限状态检查脚本执行完成", "/tmp/ahk_rs_permission_status_done.txt")
