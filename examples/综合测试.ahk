; ========================================
; AHK-RS 综合功能测试
; 测试所有已修复的功能
; ========================================

; 1. 注释支持测试
; 这是一个单行注释
; 注释应该被正确忽略

; 2. 布尔值支持测试
enabled := true
disabled := false
flag := true

; 3. 基本数据类型测试
name := "AHK-RS"
version := "0.2.0"
count := 42
pi := 3.14159

; 4. 算术运算测试
x := 10
y := 5
sum := x + y
difference := x - y
product := x * y
quotient := x / y

; 5. 比较运算符测试
is_greater := x > y
is_less := y < x
is_equal := x = x
is_not_equal := x != y
is_greater_equal := x >= y
is_less_equal := y <= x

; 6. 复杂表达式测试
complex_result := (x + y) * 2 - 1

; 7. 条件语句测试
if enabled {
    status := "系统已启用"
}

if x > y {
    comparison_result := "x 大于 y"
}

; 8. 循环语法测试（传统语法）
counter1 := 0
Loop, 3 {
    counter1 := counter1 + 1
}

; 9. 循环语法测试（新语法）
counter2 := 0
Loop 2 {
    counter2 := counter2 + 1
}

; 10. 字符串操作测试
greeting := "Hello" + " " + "World"
message := "计数器1: " + "3"

; 11. 嵌套条件测试
if enabled {
    if x > 5 {
        nested_result := "嵌套条件成功"
    }
}
