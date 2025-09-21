# AHK-RS 示例脚本

这个目录包含了 AHK-RS 的示例脚本，展示了当前支持的功能和语法。

## 📁 文件说明

### 简单示例.ahk
- **描述**: 基础功能演示脚本
- **功能**: 变量赋值、算术运算、基本计算
- **状态**: ✅ 可运行
- **用法**:
  ```bash
  # 语法检查
  ahk-rs check examples/简单示例.ahk

  # 运行脚本
  ahk-rs run examples/简单示例.ahk
  ```

### 可运行示例.ahk
- **描述**: 去除注释的完整功能演示脚本
- **功能**: 变量赋值、算术运算、复杂计算
- **状态**: ✅ 可运行
- **用法**:
  ```bash
  # 语法检查
  ahk-rs check examples/可运行示例.ahk

  # 运行脚本
  ahk-rs run examples/可运行示例.ahk
  ```

### 完整示例.ahk
- **描述**: 完整功能演示脚本（所有支持的功能）
- **功能**: 全面的语法示例，包括条件、循环、复杂表达式
- **状态**: ✅ 可运行
- **用法**:
  ```bash
  # 语法检查
  ahk-rs check examples/完整示例.ahk

  # 运行脚本
  ahk-rs run examples/完整示例.ahk
  ```

### 测试行末注释.ahk
- **描述**: 行末注释功能测试脚本
- **功能**: 测试各种语句的行末注释支持
- **状态**: ✅ 可运行
- **用法**:
  ```bash
  # 语法检查
  ahk-rs check examples/测试行末注释.ahk

  # 运行脚本
  ahk-rs run examples/测试行末注释.ahk
  ```

### 基础示例.ahk
- **描述**: 带详细注释的参考脚本
- **功能**: 全面的语法示例和详细说明
- **状态**: ✅ 可运行（包含行末注释）
- **用法**:
  ```bash
  # 语法检查
  ahk-rs check examples/基础示例.ahk

  # 运行脚本
  ahk-rs run examples/基础示例.ahk
  ```

## 🚀 如何使用示例

### 1. 检查语法
在运行脚本之前，建议先检查语法：
```bash
ahk-rs check examples/简单示例.ahk
```

### 2. 运行脚本
```bash
ahk-rs run examples/简单示例.ahk
```

### 3. 交互式测试
使用 REPL 模式逐行测试代码：
```bash
ahk-rs repl
```

然后输入脚本中的代码行，例如：
```
ahk> x := 10
x = 10
ahk> y := 5
x = 10
y = 5
ahk> result := x + y
x = 10
y = 5
result = 15
```

## 📚 当前支持的功能

### ✅ 已支持
- **注释**: `;` 单行注释和行末注释
- **变量赋值**: `variable := value`
- **数据类型**: 字符串、整数、浮点数、布尔值（`true`/`false`）
- **算术运算**: `+`, `-`, `*`, `/`
- **比较运算符**: `>`, `<`, `=`, `!=`, `>=`, `<=`
- **逻辑运算符**: `and`, `or`, `not`
- **基本表达式**: 括号、运算优先级
- **条件语句**: `if condition { } else { }` 和 `else if`
- **循环语句**: `Loop count { }` 和 `Loop, count { }`
- **字符串连接**: `"Hello" + " " + "World"`
- **嵌套结构**: 嵌套条件和复杂表达式

### 🚧 开发中
- **While循环**: `While condition { }`
- **For循环**: `For variable in iterable { }`
- **字符串操作**: 查找、替换、分割
- **数组和对象**: `[1,2,3]`, `{key: value}`
- **函数定义**: `Function(param) { }`
- **热键**: `^j::Send, Hello`
- **热字符串**: `::btw::by the way`

### 📋 计划支持
- **内置函数**: `StrLen()`, `SubStr()`, `FileRead()` 等
- **窗口管理**: `WinActivate`, `WinClose` 等
- **鼠标和键盘**: `Click`, `Send` 等
- **文件操作**: 读写文件、目录操作
- **注册表操作**: 读写注册表项
- **网络功能**: HTTP 请求等

## 🎯 示例脚本详解

### 简单示例.ahk 功能说明

```autohotkey
; 1. 字符串变量
name := "AHK-RS"
version := "0.1.0"

; 2. 数值变量和算术运算
x := 10
y := 5
addition := x + y        ; 15
subtraction := x - y     ; 5
multiplication := x * y  ; 50
division := x / y        ; 2

; 3. 实用计算
celsius := 25
fahrenheit := celsius * 9 / 5 + 32  ; 77

; 4. 几何计算
radius := 5
pi := 3.14159
area := pi * radius * radius  ; 78.53975
```

## 🔧 调试技巧

### 1. 使用 REPL 调试
```bash
ahk-rs repl
ahk> x := 10
ahk> y := x + 5
ahk> vars  # 查看所有变量
```

### 2. 分段测试
将复杂脚本分解为小段，逐个测试：
```bash
# 测试基本赋值
ahk-rs exec "x := 42"

# 测试算术运算
ahk-rs exec "x := 10; y := x + 5"
```

### 3. 语法验证
```bash
# 检查语法错误
ahk-rs check your_script.ahk
```

### 4. 详细日志
```bash
# 启用调试输出
ahk-rs --debug run your_script.ahk
```

## ⚠️ 注意事项

### 当前限制
1. **字符串连接**: 仅支持 `+` 操作符，不支持 `.` 操作符
   - ❌ 错误: `result := str1 . str2`
   - ✅ 正确: `result := str1 + str2`
2. **While和For循环**: 尚未完全实现
3. **数组和对象**: 尚未实现
4. **函数定义**: 尚未实现
5. **热键和热字符串**: 基础解析已实现，但执行功能待完善

### 最佳实践
1. **保持简单**: 使用基础的语法结构
2. **逐步测试**: 先测试小段代码再组合
3. **避免复杂嵌套**: 将复杂逻辑分解为简单步骤
4. **使用 REPL**: 交互式测试可以快速发现问题

## 🚀 下一步

1. **学习基础语法**: 从简单示例开始
2. **查看文档**: 阅读 [用户指南](../docs/用户指南.md)
3. **参与开发**: 查看 [设计文档](../design.md) 了解架构
4. **反馈问题**: 在 GitHub 提交 Issue 或建议

## 📞 获取帮助

- **文档**: 查看 [docs](../docs/) 目录下的详细文档
- **FAQ**: 参考 [常见问题](../docs/常见问题.md)
- **GitHub**: 提交 Issue 或参与 Discussion
- **REPL**: 使用 `ahk-rs repl` 进行交互式测试

---

**提示**: 随着项目开发进展，示例脚本会持续更新。建议定期查看最新版本。
