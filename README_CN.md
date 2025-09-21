# AHK-RS 使用手册

## 简介

AHK-RS 是一个用 Rust 语言实现的跨平台 AutoHotkey 克隆项目。它提供了与原版 AutoHotkey 兼容的语法和功能，同时支持 Windows、Linux 和 macOS 三大操作系统。

## 特性

- 🚀 **高性能**: 基于 Rust 实现，运行速度快，内存占用低
- 🌍 **跨平台**: 支持 Windows、Linux、macOS
- 🔧 **完整功能**: 支持热键、热字符串、窗口管理、键盘模拟等
- 📦 **易于集成**: 提供嵌入式 API，可集成到其他应用程序
- 🛠️ **开发友好**: 提供 CLI 工具、REPL 交互模式和语法检查

## 安装

### 从源码编译

```bash
# 克隆仓库
git clone <repository-url>
cd ahk-rs

# 编译发布版本
cargo build --release

# 可执行文件位于 target/release/ahk-rs
```

### 系统要求

- Rust 1.70 或更高版本
- 支持的操作系统：Windows 10+、Linux、macOS 10.14+

## 快速开始

### 1. 创建第一个脚本

创建一个名为 `hello.ahk` 的文件：

```autohotkey
; 变量赋值
message := "Hello, AHK-RS!"
x := 42
y := x + 8

; 简单的条件判断
if x > 40 {
    result := "x 大于 40"
} else {
    result := "x 不大于 40"
}
```

### 2. 运行脚本

```bash
# 运行脚本文件
./target/release/ahk-rs run hello.ahk

# 或者直接执行代码
./target/release/ahk-rs exec "x := 42; y := x + 8"
```

### 3. 语法检查

```bash
# 检查脚本语法是否正确
./target/release/ahk-rs check hello.ahk
```

## CLI 命令详解

### 基本用法

```bash
ahk-rs [选项] [脚本文件] [命令]
```

### 命令列表

#### `run` - 运行脚本
```bash
# 运行脚本文件
ahk-rs run script.ahk

# 启用平台支持（热键等功能）
ahk-rs run --platform script.ahk
```

#### `exec` - 直接执行代码
```bash
# 执行单行代码
ahk-rs exec "x := 42"

# 执行多行代码
ahk-rs exec "x := 10
y := x * 2"

# 启用平台支持
ahk-rs exec --platform "^j::Send, Hello!"
```

#### `check` - 语法检查
```bash
# 检查脚本语法
ahk-rs check script.ahk
```

#### `info` - 平台信息
```bash
# 显示当前平台信息和功能支持状态
ahk-rs info
```

#### `repl` - 交互模式
```bash
# 启动交互式 REPL
ahk-rs repl
```

### 全局选项

- `-v, --verbose`: 启用详细日志输出
- `-d, --debug`: 启用调试日志输出
- `-h, --help`: 显示帮助信息
- `-V, --version`: 显示版本信息

## REPL 交互模式

REPL（Read-Eval-Print Loop）模式允许您交互式地执行 AHK 代码：

```bash
$ ahk-rs repl
AHK-RS Interactive REPL
Type 'exit' to quit, 'help' for help

ahk> x := 42
x = 42
ahk> y := x + 8
x = 42
y = 50
ahk> vars
Variables:
  x = 42
  y = 50
ahk> help
Available commands:
  exit, quit - 退出 REPL
  help - 显示帮助
  vars - 显示所有变量
  clear - 清除所有变量
  任何其他输入将作为 AHK 代码执行
ahk> exit
Goodbye!
```

## 支持的 AHK 语法

> **最新更新**: 现已支持完整的注释功能（包括行末注释）、布尔值、完整的比较运算符、循环语法和 else if 语句！

### 变量和数据类型

```autohotkey
; 字符串
name := "AHK-RS"
message := "Hello, World!"

; 数字
integer := 42
float := 3.14

; 布尔值（现已支持）
flag := true
enabled := false
```

### 算术运算

```autohotkey
; 基本运算
result := 10 + 5    ; 加法
result := 10 - 5    ; 减法
result := 10 * 5    ; 乘法
result := 10 / 5    ; 除法

; 复合运算
x := 10
y := 20
z := (x + y) * 2
```

### 条件语句

```autohotkey
; if-else 语句
if x > 10 {
    message := "x 大于 10"
} else {
    message := "x 不大于 10"
}

; 嵌套条件
if x > 0 {
    if x < 100 {
        range := "0-100"
    } else {
        range := "100+"
    }
} else {
    range := "负数"
}
```

### 循环

```autohotkey
; Loop 循环
i := 1
Loop, 5 {
    counter := i
    i := i + 1
}
```

### 热键（计划支持）

```autohotkey
; Ctrl+J 热键
^j::Send, Hello from AHK-RS!

; Alt+F4 热键
!F4::WinClose, A
```

### 热字符串（计划支持）

```autohotkey
; 文本替换
::btw::by the way
::ahk::AutoHotkey
```

## 嵌入式 API

AHK-RS 提供了 Rust API，可以嵌入到其他应用程序中：

```rust
use ahk_rt::{Engine, Runtime};

// 基本引擎使用
let mut engine = Engine::new();
engine.execute_script("x := 42")?;
let vars = engine.get_variables();

// 完整运行时（包含平台支持）
let mut runtime = Runtime::new()?;
runtime.execute_script("^j::Send, Hello!")?;
```

## 平台支持状态

| 功能 | Windows | Linux | macOS |
|------|---------|-------|-------|
| 基本脚本执行 | ✅ | ✅ | ✅ |
| 热键注册 | ✅ | 🚧 | 🚧 |
| 键盘模拟 | ✅ | 🚧 | 🚧 |
| 窗口管理 | ✅ | 🚧 | 🚧 |
| 鼠标控制 | ✅ | 🚧 | 🚧 |

- ✅ 完全支持
- 🚧 开发中
- ❌ 不支持

## 故障排除

### 常见问题

1. **编译错误**
   ```bash
   # 确保 Rust 版本 >= 1.70
   rustc --version
   
   # 更新 Rust
   rustup update
   ```

2. **权限错误（热键功能）**
   - Windows: 以管理员身份运行
   - Linux: 确保有 X11 访问权限
   - macOS: 在系统偏好设置中授予辅助功能权限

3. **脚本语法错误**
   ```bash
   # 使用 check 命令验证语法
   ahk-rs check your_script.ahk
   ```

### 调试模式

启用详细日志以获取更多信息：

```bash
# 详细模式
ahk-rs --verbose run script.ahk

# 调试模式
ahk-rs --debug run script.ahk
```

## 开发路线图

- [x] **阶段 0**: 项目设置和基础架构
- [x] **阶段 1**: 词法分析器和语法分析器
- [x] **阶段 2**: 虚拟机和运行时
- [x] **阶段 3**: 平台抽象层
- [ ] **阶段 4**: 内置命令迁移
- [ ] **阶段 5**: 跨平台打包和 CI

## 贡献

欢迎贡献代码！请查看 [CONTRIBUTING.md](CONTRIBUTING.md) 了解详细信息。

## 许可证

本项目采用 MIT 或 Apache-2.0 双重许可证。详见 [LICENSE-MIT](LICENSE-MIT) 和 [LICENSE-APACHE](LICENSE-APACHE)。

## 联系方式

- 问题反馈：[GitHub Issues](https://github.com/your-repo/ahk-rs/issues)
- 功能请求：[GitHub Discussions](https://github.com/your-repo/ahk-rs/discussions)
