; 这是一个注释测试
; 测试注释是否被正确忽略

; 1. 布尔值测试
enabled := true
disabled := false

; 2. 算术运算测试
x := 10
y := 5
sum := x + y
diff := x - y

; 3. 比较运算符测试
is_greater := x > y
is_equal := x = x
is_not_equal := x != y
is_less_equal := y <= x
is_greater_equal := x >= y

; 4. 逻辑运算测试
and_result := enabled and (x > y)
or_result := disabled or (x > y)
not_result := not disabled

; 5. 条件语句测试
if enabled {
    result := "启用"
} else {
    result := "禁用"
}

; 6. 循环测试（传统语法）
Loop, 3 {
    counter := counter + 1
}

; 7. 循环测试（新语法）
Loop 2 {
    counter2 := counter2 + 1
}

; 8. 字符串连接测试
greeting := "Hello" + " " + "World"

; 9. 复杂表达式测试
complex := (x + y) * 2 - 1

; 10. 嵌套条件测试
if x > 5 {
    if y < 10 {
        nested_result := "条件满足"
    }
}
