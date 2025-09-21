; AHK-RS 完整功能示例脚本
; 这个文件演示了 AHK-RS 当前支持的所有功能

; ==========================================
; 1. 变量和数据类型
; ==========================================

; 字符串变量
name := "AHK-RS"
message := "Hello, World!"
empty_string := ""

; 数值变量
integer_num := 42
float_num := 3.14159
negative_num := -10

; 布尔变量
is_enabled := true
is_disabled := false

; ==========================================
; 2. 算术运算
; ==========================================

x := 10
y := 5

addition := x + y
subtraction := x - y
multiplication := x * y
division := x / y

; 复合运算
complex_calc := (x + y) * 2 - 1

; ==========================================
; 3. 比较运算
; ==========================================

; 基本比较
is_greater := x > y
is_less := y < x
is_equal := x = x
is_not_equal := x != y

; 复合比较
is_greater_equal := x >= y
is_less_equal := y <= x

; ==========================================
; 4. 条件语句
; ==========================================

; 简单条件
if is_enabled {
    status := "系统已启用"
}

; 条件与比较
if x > y {
    comparison_result := "x 大于 y"
}

; 嵌套条件
if is_enabled {
    if x > 5 {
        nested_result := "嵌套条件成功"
    }
}

; ==========================================
; 5. 循环语句
; ==========================================

; 传统循环语法
counter1 := 0
Loop, 3 {
    counter1 := counter1 + 1
}

; 新循环语法
counter2 := 0
Loop 2 {
    counter2 := counter2 + 1
}

; ==========================================
; 6. 字符串操作
; ==========================================

; 字符串连接
greeting := "Hello" + " " + "World"
full_name := "AHK" + "-" + "RS"

; ==========================================
; 7. 实用计算示例
; ==========================================

; 温度转换
celsius := 25
fahrenheit := celsius * 9 / 5 + 32

; 几何计算
radius := 5
pi := 3.14159
area := pi * radius * radius

; 简单利息计算
principal := 10000
rate := 5
years := 3
simple_interest := principal * rate * years / 100

; ==========================================
; 8. 复杂表达式
; ==========================================

; 数学表达式
result1 := (x + y) * (x - y)
result2 := x * x + y * y
result3 := (x + y) / 2

; 逻辑表达式
logic1 := is_enabled and (x > y)
logic2 := is_disabled or (x < y)
logic3 := not is_disabled

; ==========================================
; 9. 条件分支
; ==========================================

score := 85

if score >= 90 {
    grade := "A"
} else {
    if score >= 80 {
        grade := "B"
    } else {
        grade := "C"
    }
}

; ==========================================
; 10. 实际应用示例
; ==========================================

; 用户年龄和收入
age := 25
income := 50000

; 资格检查
if age >= 18 {
    if income >= 30000 {
        eligible := true
        status_message := "符合条件"
    } else {
        eligible := false
        status_message := "收入不足"
    }
} else {
    eligible := false
    status_message := "年龄不够"
}

; 计数器循环示例
total := 0
Loop 5 {
    total := total + 10
}

; 条件计数
positive_count := 0
numbers := 5
Loop 3 {
    if numbers > 0 {
        positive_count := positive_count + 1
    }
    numbers := numbers - 2
}
