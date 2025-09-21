; AHK-RS 基础示例脚本
; 这个文件演示了 AHK-RS 当前支持的基本功能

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

; 基本运算
x := 10
y := 5

addition := x + y        ; 15
subtraction := x - y     ; 5
multiplication := x * y  ; 50
division := x / y        ; 2

; 复合运算
complex_calc := (x + y) * 2 - 1    ; 29

; ==========================================
; 3. 条件语句
; ==========================================

; 简单条件
score := 85

if score >= 90 {
    grade := "优秀"
} else if score >= 80 {
    grade := "良好"
} else if score >= 70 {
    grade := "中等"
} else if score >= 60 {
    grade := "及格"
} else {
    grade := "不及格"
}

; 嵌套条件
age := 25
income := 50000

if age >= 18 {
    if income > 30000 {
        status := "成年高收入"
    } else {
        status := "成年低收入"
    }
} else {
    status := "未成年"
}

; ==========================================
; 4. 循环语句
; ==========================================

; 计数循环
total := 0
i := 1
Loop, 10 {
    total := total + i
    i := i + 1
}

; 阶乘计算
factorial_num := 5
factorial_result := 1
counter := 1
Loop, 5 {
    factorial_result := factorial_result * counter
    counter := counter + 1
}

; 斐波那契数列（前10项）
fib_a := 0
fib_b := 1
fib_count := 1
Loop, 8 {
    fib_temp := fib_a + fib_b
    fib_a := fib_b
    fib_b := fib_temp
    fib_count := fib_count + 1
}

; ==========================================
; 5. 字符串操作（基础）
; ==========================================

; 字符串赋值
first_name := "张"
last_name := "三"

; 注意：字符串连接功能正在开发中
; full_name := first_name . last_name

; ==========================================
; 6. 数组和对象（计划功能）
; ==========================================

; 注意：以下功能正在开发中，当前版本不支持

; 数组示例（计划功能）
; numbers := [1, 2, 3, 4, 5]
; names := ["Alice", "Bob", "Charlie"]

; 对象示例（计划功能）
; person := {name: "张三", age: 25, city: "北京"}

; ==========================================
; 7. 实用计算示例
; ==========================================

; 温度转换（摄氏度转华氏度）
celsius := 25
fahrenheit := celsius * 9 / 5 + 32

; 圆的面积计算
radius := 5
pi := 3.14159
area := pi * radius * radius

; 复利计算
principal := 10000    ; 本金
rate := 5            ; 年利率（百分比）
years := 3           ; 年数

; 简化的复利计算（实际应该用幂运算）
amount := principal
year_counter := 1
Loop, 3 {
    amount := amount + amount * rate / 100
    year_counter := year_counter + 1
}

; ==========================================
; 8. 条件逻辑示例
; ==========================================

; 判断奇偶数
test_number := 17
remainder := test_number - (test_number / 2) * 2

if remainder = 0 {
    number_type := "偶数"
} else {
    number_type := "奇数"
}

; 判断年份是否为闰年（简化版）
year := 2024
is_leap_year := false

; 简化的闰年判断
if year / 4 * 4 = year {
    if year / 100 * 100 = year {
        if year / 400 * 400 = year {
            is_leap_year := true
        } else {
            is_leap_year := false
        }
    } else {
        is_leap_year := true
    }
}

; ==========================================
; 9. 数据验证示例
; ==========================================

; 验证用户输入（模拟）
user_age := 25
user_email := "user@example.com"

; 年龄验证
if user_age >= 0 {
    if user_age <= 120 {
        age_valid := true
    } else {
        age_valid := false
    }
} else {
    age_valid := false
}

; ==========================================
; 10. 游戏逻辑示例
; ==========================================

; 简单的猜数字游戏逻辑
secret_number := 42
user_guess := 35

if user_guess = secret_number {
    game_result := "恭喜！猜对了！"
} else if user_guess < secret_number {
    game_result := "太小了，再试试！"
} else {
    game_result := "太大了，再试试！"
}

; 计算分数
attempts := 3
max_score := 100
score_penalty := 10
final_score := max_score - (attempts - 1) * score_penalty

; ==========================================
; 脚本执行完成
; ==========================================

; 所有变量都已设置完成
; 可以使用 REPL 模式查看变量值：
; ahk-rs repl
; 然后输入 "vars" 查看所有变量
