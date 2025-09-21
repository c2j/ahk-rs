; AHK-RS 内建函数演示脚本
; 展示新实现的内建函数功能

; ==========================================
; 字符串处理函数演示
; ==========================================

; 字符串长度
text := "Hello, AHK-RS!"
length := StrLen(text)  ; 应该是 14

; 子字符串提取
greeting := SubStr(text, 1, 5)    ; "Hello"
name := SubStr(text, 8, 6)       ; "AHK-RS"

; 大小写转换
upper_text := StrUpper(text)      ; "HELLO, AHK-RS!"
lower_text := StrLower(text)      ; "hello, ahk-rs!"

; 去除空白
messy_text := "  Hello World  "
clean_text := Trim(messy_text)    ; "Hello World"

; 查找子字符串
position := InStr(text, "AHK")    ; 应该是 8

; ==========================================
; 数学函数演示
; ==========================================

; 绝对值
negative := -42
positive := Abs(negative)         ; 42

; 四舍五入
decimal := 3.7
rounded := Round(decimal)         ; 4

; 向下取整
floor_val := Floor(3.9)          ; 3

; 向上取整
ceil_val := Ceil(3.1)            ; 4

; 平方根
square := 16
root := Sqrt(square)             ; 4

; 随机数
random1 := Random()              ; 0-99
random2 := Random(10)            ; 0-10
random3 := Random(5, 15)         ; 5-15

; ==========================================
; 系统函数演示
; ==========================================

; 获取系统时间戳
start_time := A_TickCount()

; 延时 100 毫秒
Sleep(100)

; 再次获取时间戳
end_time := A_TickCount()
elapsed := end_time - start_time  ; 应该约为 100

; ==========================================
; 复合运算演示
; ==========================================

; 字符串处理链
original := "  Hello, World!  "
processed := StrUpper(Trim(original))  ; "HELLO, WORLD!"

; 数学计算链
value := 25
result := Round(Sqrt(Abs(value)))      ; 5

; 字符串分析
sentence := "The quick brown fox"
word_count := 4  ; 手动计算，实际可以用更复杂的逻辑
first_word := SubStr(sentence, 1, 3)   ; "The"
last_pos := InStr(sentence, "fox")     ; 17

; ==========================================
; 条件判断与函数结合
; ==========================================

; 根据字符串长度判断
input := "AHK-RS"
input_length := StrLen(input)

if input_length > 5 {
    status := "长字符串"
} else {
    status := "短字符串"
}

; 根据随机数判断
dice := Random(1, 6)
if dice >= 4 {
    luck := "好运"
} else {
    luck := "一般"
}

; ==========================================
; 实用示例：文本处理
; ==========================================

; 处理用户输入（模拟）
user_input := "  John Doe  "
clean_name := Trim(user_input)
name_length := StrLen(clean_name)
first_name := SubStr(clean_name, 1, InStr(clean_name, " ") - 1)
last_name := SubStr(clean_name, InStr(clean_name, " ") + 1)

; 格式化输出
formatted := StrUpper(first_name) + " " + StrUpper(last_name)

; ==========================================
; 实用示例：数值计算
; ==========================================

; 计算圆的面积和周长
radius := 5
pi := 3.14159
area := pi * radius * radius
circumference := 2 * pi * radius

; 四舍五入到整数
area_rounded := Round(area)           ; 79
circumference_rounded := Round(circumference)  ; 31

; ==========================================
; 性能测试示例
; ==========================================

; 测量字符串操作性能
perf_start := A_TickCount()

; 执行一些字符串操作
test_string := "Performance Test String"
counter := 0
Loop, 100 {
    temp := StrUpper(test_string)
    temp := StrLower(temp)
    temp := Trim(temp)
    counter := counter + 1
}

perf_end := A_TickCount()
perf_duration := perf_end - perf_start

; 所有变量都已设置完成
; 使用 REPL 查看结果：ahk-rs repl 然后输入 vars
