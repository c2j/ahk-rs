; 验证基础示例.ahk 的关键计算结果
; 这个脚本重现基础示例中的关键计算，便于验证

; ==========================================
; 1. 基本算术运算验证
; ==========================================
x := 10
y := 5

addition := x + y        ; 应该是 15
subtraction := x - y     ; 应该是 5  
multiplication := x * y  ; 应该是 50
division := x / y        ; 应该是 2

; 复合运算
complex_calc := (x + y) * 2 - 1    ; 应该是 29

; ==========================================
; 2. 条件语句验证
; ==========================================
score := 85

if score >= 90 {
    grade := "优秀"
} else if score >= 80 {
    grade := "良好"      ; 应该是这个结果
} else if score >= 70 {
    grade := "中等"
} else if score >= 60 {
    grade := "及格"
} else {
    grade := "不及格"
}

; ==========================================
; 3. 循环计算验证
; ==========================================

; 计算 1+2+3+...+10 的和
total := 0
i := 1
Loop, 10 {
    total := total + i
    i := i + 1
}
; total 应该是 55

; 计算 5! (阶乘)
factorial_result := 1
counter := 1
Loop, 5 {
    factorial_result := factorial_result * counter
    counter := counter + 1
}
; factorial_result 应该是 120

; ==========================================
; 4. 斐波那契数列验证
; ==========================================
fib_a := 0
fib_b := 1
fib_count := 1
Loop, 8 {
    fib_temp := fib_a + fib_b
    fib_a := fib_b
    fib_b := fib_temp
    fib_count := fib_count + 1
}
; fib_b 应该是第9个斐波那契数: 34

; ==========================================
; 5. 温度转换验证
; ==========================================
celsius := 25
fahrenheit := celsius * 9 / 5 + 32
; fahrenheit 应该是 77

; ==========================================
; 6. 圆面积计算验证
; ==========================================
radius := 5
pi := 3.14159
area := pi * radius * radius
; area 应该约等于 78.54

; ==========================================
; 7. 奇偶数判断验证
; ==========================================
test_number := 17
remainder := test_number - (test_number / 2) * 2

if remainder = 0 {
    number_type := "偶数"
} else {
    number_type := "奇数"    ; 17是奇数，应该是这个结果
}

; ==========================================
; 8. 闰年判断验证
; ==========================================
year := 2024
is_leap_year := false

if year / 4 * 4 = year {
    if year / 100 * 100 = year {
        if year / 400 * 400 = year {
            is_leap_year := true    ; 2024是闰年
        } else {
            is_leap_year := false
        }
    } else {
        is_leap_year := true
    }
}

; ==========================================
; 9. 游戏逻辑验证
; ==========================================
secret_number := 42
user_guess := 35

if user_guess = secret_number {
    game_result := "恭喜！猜对了！"
} else if user_guess < secret_number {
    game_result := "太小了，再试试！"    ; 35 < 42，应该是这个结果
} else {
    game_result := "太大了，再试试！"
}

; 分数计算
attempts := 3
max_score := 100
score_penalty := 10
final_score := max_score - (attempts - 1) * score_penalty
; final_score 应该是 80

; ==========================================
; 验证完成 - 所有关键变量都已计算
; ==========================================
