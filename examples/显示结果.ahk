; 显示计算结果的脚本
; 这个脚本会执行计算并通过变量名显示结果

; ==========================================
; 基本算术运算
; ==========================================
x := 10
y := 5

addition := x + y        ; 15
subtraction := x - y     ; 5
multiplication := x * y  ; 50
division := x / y        ; 2
complex_calc := (x + y) * 2 - 1    ; 29

; ==========================================
; 条件判断
; ==========================================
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

; ==========================================
; 循环计算 - 1到5的和
; ==========================================
sum := 0
counter := 1
Loop, 5 {
    sum := sum + counter
    counter := counter + 1
}

; ==========================================
; 阶乘计算 - 4!
; ==========================================
factorial := 1
fact_counter := 1
Loop, 4 {
    factorial := factorial * fact_counter
    fact_counter := fact_counter + 1
}

; ==========================================
; 温度转换
; ==========================================
celsius := 25
fahrenheit := celsius * 9 / 5 + 32

; ==========================================
; 布尔值测试
; ==========================================
enabled := true
disabled := false

; ==========================================
; 奇偶数判断
; ==========================================
test_number := 17
remainder := test_number - (test_number / 2) * 2

if remainder = 0 {
    number_type := "偶数"
} else {
    number_type := "奇数"
}

; ==========================================
; 游戏逻辑
; ==========================================
secret_number := 42
user_guess := 35

if user_guess = secret_number {
    game_result := "恭喜！猜对了！"
} else if user_guess < secret_number {
    game_result := "太小了，再试试！"
} else {
    game_result := "太大了，再试试！"
}

; 计算完成 - 使用 REPL 的 vars 命令查看所有结果
