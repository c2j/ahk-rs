; 测试行末注释功能
; 这个脚本测试行末注释是否正常工作

; 变量赋值与行末注释
x := 10        ; 这是x的值
y := 5         ; 这是y的值
name := "AHK-RS"  ; 程序名称

; 算术运算与行末注释
sum := x + y      ; 计算和
diff := x - y     ; 计算差
product := x * y  ; 计算积
quotient := x / y ; 计算商

; 布尔值与行末注释
enabled := true   ; 启用标志
disabled := false ; 禁用标志

; 比较运算与行末注释
is_greater := x > y    ; x是否大于y
is_equal := x = x      ; x是否等于自己
is_not_equal := x != y ; x是否不等于y

; 条件语句与行末注释
if enabled {           ; 如果启用
    status := "运行中" ; 设置状态
} else {               ; 否则
    status := "停止"   ; 设置为停止
}

; else if 测试
score := 85            ; 分数
if score >= 90 {       ; 优秀
    grade := "A"       ; A等级
} else if score >= 80 { ; 良好
    grade := "B"       ; B等级
} else {               ; 其他
    grade := "C"       ; C等级
}

; 循环与行末注释
counter := 0           ; 初始化计数器
Loop, 3 {              ; 循环3次
    counter := counter + 1  ; 增加计数器
}
