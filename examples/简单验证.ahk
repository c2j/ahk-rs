; 简单验证脚本 - 测试基础示例的关键计算

; 基本算术
x := 10
y := 5
addition := x + y
subtraction := x - y
multiplication := x * y
division := x / y
complex_calc := (x + y) * 2 - 1

; 条件判断
score := 85
if score >= 80 {
    grade := "良好"
}

; 简单循环 - 计算1到5的和
sum := 0
counter := 1
Loop, 5 {
    sum := sum + counter
    counter := counter + 1
}

; 阶乘计算 - 计算3!
factorial := 1
fact_counter := 1
Loop, 3 {
    factorial := factorial * fact_counter
    fact_counter := fact_counter + 1
}

; 温度转换
celsius := 25
fahrenheit := celsius * 9 / 5 + 32

; 布尔值测试
enabled := true
disabled := false
