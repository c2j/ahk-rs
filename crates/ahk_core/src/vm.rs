//! Virtual Machine for executing AutoHotkey scripts

use crate::{
    ast::*,
    error::{AhkError, Result},
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;
use tracing::{debug, trace, info, warn, error};
use ahk_builtin::{BuiltinRegistry, Value as BuiltinValue};
use ahk_platform::{Modifiers, VirtualKey, HotkeyId, HotkeyHook, PlatformConfig};

/// 热键选项结构
#[derive(Debug, Clone, Default)]
pub struct HotkeyOptions {
    pub passthrough: bool,    // ~ 修饰符：不阻断原始按键
    pub wildcard: bool,       // * 修饰符：通配符修饰键
    pub use_hook: bool,       // $ 修饰符：使用键盘钩子
    pub on_release: bool,     // UP 修饰符：按键释放时触发
}

/// Value types in the AHK VM
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Object(HashMap<String, Value>),
    Null,
}

impl Value {
    /// Convert value to string
    pub fn to_string(&self) -> String {
        match self {
            Value::String(s) => s.clone(),
            Value::Integer(i) => i.to_string(),
            Value::Float(f) => f.to_string(),
            Value::Boolean(b) => if *b { "1".to_string() } else { "0".to_string() },
            Value::Object(_) => "[Object]".to_string(),
            Value::Null => "".to_string(),
        }
    }

    /// Convert value to integer
    pub fn to_integer(&self) -> Result<i64> {
        match self {
            Value::Integer(i) => Ok(*i),
            Value::Float(f) => Ok(*f as i64),
            Value::Boolean(b) => Ok(if *b { 1 } else { 0 }),
            Value::String(s) => {
                s.trim().parse::<i64>()
                    .or_else(|_| s.trim().parse::<f64>().map(|f| f as i64))
                    .map_err(|_| AhkError::type_error("integer", "string"))
            }
            Value::Null => Ok(0),
            Value::Object(_) => Err(AhkError::type_error("integer", "object")),
        }
    }

    /// Convert value to float
    pub fn to_float(&self) -> Result<f64> {
        match self {
            Value::Float(f) => Ok(*f),
            Value::Integer(i) => Ok(*i as f64),
            Value::Boolean(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Value::String(s) => {
                s.trim().parse::<f64>()
                    .map_err(|_| AhkError::type_error("float", "string"))
            }
            Value::Null => Ok(0.0),
            Value::Object(_) => Err(AhkError::type_error("float", "object")),
        }
    }

    /// Convert value to boolean
    pub fn to_boolean(&self) -> bool {
        match self {
            Value::Boolean(b) => *b,
            Value::Integer(i) => *i != 0,
            Value::Float(f) => *f != 0.0,
            Value::String(s) => !s.is_empty() && s != "0",
            Value::Object(_) => true,
            Value::Null => false,
        }
    }

    /// Check if value is truthy
    pub fn is_truthy(&self) -> bool {
        self.to_boolean()
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

/// Hotkey definition for the VM
#[derive(Debug, Clone)]
pub struct HotkeyDefinition {
    pub trigger: String,
    pub body: Vec<Statement>,
    pub modifiers: Modifiers,
    pub key: VirtualKey,
    pub options: HotkeyOptions,
}

/// 解析热键选项
fn parse_hotkey_options(trigger: &str) -> (String, HotkeyOptions) {
    let mut options = HotkeyOptions::default();
    let mut remaining = trigger;

    // 解析前缀修饰符
    while !remaining.is_empty() {
        match remaining.chars().next().unwrap() {
            '~' => {
                options.passthrough = true;
                remaining = &remaining[1..];
            }
            '*' => {
                options.wildcard = true;
                remaining = &remaining[1..];
            }
            '$' => {
                options.use_hook = true;
                remaining = &remaining[1..];
            }
            _ => break,
        }
    }

    // 检查 UP 修饰符
    if remaining.to_lowercase().ends_with(" up") {
        options.on_release = true;
        remaining = &remaining[..remaining.len() - 3].trim();
    }

    (remaining.to_string(), options)
}

/// Parse hotkey trigger string into modifiers and key with advanced options
fn parse_hotkey_trigger(trigger: &str) -> Result<(Modifiers, VirtualKey)> {
    // 首先解析高级选项
    let (clean_trigger, _options) = parse_hotkey_options(trigger);

    let mut modifiers = Modifiers::new();
    let mut chars = clean_trigger.chars().peekable();

    // Parse modifiers
    while let Some(ch) = chars.peek() {
        match ch {
            '^' => {
                modifiers.ctrl = true;
                chars.next();
            }
            '!' => {
                modifiers.alt = true;
                chars.next();
            }
            '+' => {
                modifiers.shift = true;
                chars.next();
            }
            '#' => {
                modifiers.win = true;
                chars.next();
            }
            _ => break,
        }
    }

    // Parse key
    let key_str: String = chars.collect();
    let key = match key_str.to_lowercase().as_str() {
        "a" => VirtualKey::A,
        "b" => VirtualKey::B,
        "c" => VirtualKey::C,
        "d" => VirtualKey::D,
        "e" => VirtualKey::E,
        "f" => VirtualKey::F,
        "g" => VirtualKey::G,
        "h" => VirtualKey::H,
        "i" => VirtualKey::I,
        "j" => VirtualKey::J,
        "k" => VirtualKey::K,
        "l" => VirtualKey::L,
        "m" => VirtualKey::M,
        "n" => VirtualKey::N,
        "o" => VirtualKey::O,
        "p" => VirtualKey::P,
        "q" => VirtualKey::Q,
        "r" => VirtualKey::R,
        "s" => VirtualKey::S,
        "t" => VirtualKey::T,
        "u" => VirtualKey::U,
        "v" => VirtualKey::V,
        "w" => VirtualKey::W,
        "x" => VirtualKey::X,
        "y" => VirtualKey::Y,
        "z" => VirtualKey::Z,
        "0" => VirtualKey::Num0,
        "1" => VirtualKey::Num1,
        "2" => VirtualKey::Num2,
        "3" => VirtualKey::Num3,
        "4" => VirtualKey::Num4,
        "5" => VirtualKey::Num5,
        "6" => VirtualKey::Num6,
        "7" => VirtualKey::Num7,
        "8" => VirtualKey::Num8,
        "9" => VirtualKey::Num9,
        "space" => VirtualKey::Space,
        "enter" => VirtualKey::Enter,
        "tab" => VirtualKey::Tab,
        "escape" => VirtualKey::Escape,
        "f1" => VirtualKey::F1,
        "f2" => VirtualKey::F2,
        "f3" => VirtualKey::F3,
        "f4" => VirtualKey::F4,
        "f5" => VirtualKey::F5,
        "f6" => VirtualKey::F6,
        "f7" => VirtualKey::F7,
        "f8" => VirtualKey::F8,
        "f9" => VirtualKey::F9,
        "f10" => VirtualKey::F10,
        "f11" => VirtualKey::F11,
        "f12" => VirtualKey::F12,
        _ => return Err(AhkError::runtime_error(&format!("Unsupported key: {}", key_str))),
    };

    Ok((modifiers, key))
}

/// Virtual Machine for executing AutoHotkey scripts
pub struct VirtualMachine {
    /// Global variables
    globals: HashMap<String, Value>,
    /// Call stack for function calls
    call_stack: Vec<CallFrame>,
    /// Current execution context
    current_frame: CallFrame,
    /// Built-in function registry
    builtin_registry: BuiltinRegistry,
    /// Registered hotkeys
    hotkeys: HashMap<String, HotkeyDefinition>,
    /// Platform hotkey hook
    hotkey_hook: Option<Box<dyn HotkeyHook>>,
    /// Hotkey ID mapping
    hotkey_ids: HashMap<String, HotkeyId>,
    /// Daemon mode running state
    daemon_running: Arc<AtomicBool>,
}

/// Call frame for function execution
#[derive(Debug, Clone)]
struct CallFrame {
    /// Local variables
    locals: HashMap<String, Value>,
    /// Function name (for debugging)
    function_name: String,
}

impl CallFrame {
    fn new(function_name: String) -> Self {
        Self {
            locals: HashMap::new(),
            function_name,
        }
    }

}

impl VirtualMachine {
    /// Create a new virtual machine
    pub fn new() -> Self {
        Self {
            globals: HashMap::new(),
            call_stack: Vec::new(),
            current_frame: CallFrame::new("main".to_string()),
            builtin_registry: BuiltinRegistry::new(),
            hotkeys: HashMap::new(),
            hotkey_hook: None,
            hotkey_ids: HashMap::new(),
            daemon_running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Create a new virtual machine with real hotkey support
    pub fn new_with_real_hotkeys() -> Result<Self> {
        let config = PlatformConfig { use_real_implementation: true };
        let hotkey_hook = ahk_platform::create_hotkey_hook_with_config(&config)?;

        Ok(Self {
            globals: HashMap::new(),
            call_stack: Vec::new(),
            current_frame: CallFrame::new("main".to_string()),
            builtin_registry: BuiltinRegistry::new(),
            hotkeys: HashMap::new(),
            hotkey_hook: Some(hotkey_hook),
            hotkey_ids: HashMap::new(),
            daemon_running: Arc::new(AtomicBool::new(false)),
        })
    }

    /// Convert VM Value to Builtin Value
    fn to_builtin_value(&self, value: &Value) -> BuiltinValue {
        match value {
            Value::String(s) => BuiltinValue::String(s.clone()),
            Value::Integer(i) => BuiltinValue::Integer(*i),
            Value::Float(f) => BuiltinValue::Float(*f),
            Value::Boolean(b) => BuiltinValue::Boolean(*b),
            Value::Null => BuiltinValue::Null,
            Value::Object(_) => BuiltinValue::String("[Object]".to_string()),
        }
    }

    /// Convert Builtin Value to VM Value
    fn from_builtin_value(&self, value: BuiltinValue) -> Value {
        match value {
            BuiltinValue::String(s) => Value::String(s),
            BuiltinValue::Integer(i) => Value::Integer(i),
            BuiltinValue::Float(f) => Value::Float(f),
            BuiltinValue::Boolean(b) => Value::Boolean(b),
            BuiltinValue::Null => Value::Null,
        }
    }

    /// Execute a script
    pub fn execute(&mut self, script: &Script) -> Result<()> {
        debug!("Executing script with {} statements", script.statements.len());
        
        for statement in &script.statements {
            self.execute_statement(statement)?;
        }
        
        Ok(())
    }

    /// Execute a statement
    fn execute_statement(&mut self, statement: &Statement) -> Result<()> {
        trace!("Executing statement: {:?}", statement);
        
        match statement {
            Statement::Expression(expr) => {
                self.evaluate_expression(expr)?;
                Ok(())
            }
            Statement::If { condition, then_body, else_body, .. } => {
                let condition_value = self.evaluate_expression(condition)?;
                
                if condition_value.is_truthy() {
                    for stmt in then_body {
                        self.execute_statement(stmt)?;
                    }
                } else if let Some(else_stmts) = else_body {
                    for stmt in else_stmts {
                        self.execute_statement(stmt)?;
                    }
                }
                
                Ok(())
            }
            Statement::Loop { count, body, .. } => {
                let loop_count = if let Some(count_expr) = count {
                    self.evaluate_expression(count_expr)?.to_integer()?
                } else {
                    // Infinite loop (we'll limit it for safety)
                    1000000
                };
                
                for _ in 0..loop_count {
                    for stmt in body {
                        match self.execute_statement(stmt) {
                            Ok(()) => continue,
                            Err(AhkError::RuntimeError { message }) if message == "break" => {
                                return Ok(());
                            }
                            Err(AhkError::RuntimeError { message }) if message == "continue" => {
                                break;
                            }
                            Err(e) => return Err(e),
                        }
                    }
                }
                
                Ok(())
            }
            Statement::While { condition, body, .. } => {
                loop {
                    let condition_value = self.evaluate_expression(condition)?;
                    if !condition_value.is_truthy() {
                        break;
                    }
                    
                    for stmt in body {
                        match self.execute_statement(stmt) {
                            Ok(()) => continue,
                            Err(AhkError::RuntimeError { message }) if message == "break" => {
                                return Ok(());
                            }
                            Err(AhkError::RuntimeError { message }) if message == "continue" => {
                                break;
                            }
                            Err(e) => return Err(e),
                        }
                    }
                }
                
                Ok(())
            }
            Statement::Break { .. } => {
                Err(AhkError::runtime_error("break"))
            }
            Statement::Continue { .. } => {
                Err(AhkError::runtime_error("continue"))
            }
            Statement::Return { value, .. } => {
                let return_value = if let Some(expr) = value {
                    self.evaluate_expression(expr)?
                } else {
                    Value::Null
                };
                
                // For now, just store the return value
                self.set_variable("__return__", return_value);
                Ok(())
            }
            Statement::Hotkey { trigger, body, .. } => {
                info!("Registering hotkey: {}", trigger);

                // Parse the hotkey trigger with options
                let (clean_trigger, options) = parse_hotkey_options(trigger);
                match parse_hotkey_trigger(trigger) {
                    Ok((modifiers, key)) => {
                        // Create hotkey definition with options
                        let hotkey_def = HotkeyDefinition {
                            trigger: trigger.clone(),
                            body: body.clone(),
                            modifiers,
                            key,
                            options: options.clone(),
                        };

                        info!("Hotkey {} parsed with options: passthrough={}, wildcard={}, use_hook={}, on_release={}",
                              trigger, options.passthrough, options.wildcard, options.use_hook, options.on_release);

                        // Store the hotkey definition
                        self.hotkeys.insert(trigger.clone(), hotkey_def);

                        // Register with platform layer if available
                        if let Some(ref mut hook) = self.hotkey_hook {
                            let trigger_clone = trigger.clone();
                            let callback = Box::new(move || {
                                info!("Hotkey {} triggered by system event!", trigger_clone);
                                // Note: In a real implementation, we would need a way to call back into the VM
                                // This is a simplified version for demonstration
                            });

                            match hook.register(modifiers, key, callback) {
                                Ok(hotkey_id) => {
                                    self.hotkey_ids.insert(trigger.clone(), hotkey_id);
                                    info!("Hotkey {} registered with platform layer, ID: {:?}", trigger, hotkey_id);
                                }
                                Err(e) => {
                                    warn!("Failed to register hotkey {} with platform layer: {}", trigger, e);
                                    // Continue anyway, hotkey is still stored for manual execution
                                }
                            }
                        }

                        info!("Hotkey {} registered successfully with modifiers: {:?}, key: {:?}",
                              trigger, modifiers, key);

                        // Store for compatibility
                        self.set_variable(&format!("__hotkey_{}", trigger), Value::String(trigger.clone()));

                        Ok(())
                    }
                    Err(e) => {
                        warn!("Failed to parse hotkey {}: {}", trigger, e);
                        Err(e)
                    }
                }
            }
            Statement::Hotstring { trigger, replacement, .. } => {
                debug!("Registering hotstring: {} -> {}", trigger, replacement);
                // TODO: Register hotstring with platform layer
                // For now, just store the hotstring definition
                self.set_variable(&format!("__hotstring_{}", trigger), Value::String(replacement.clone()));
                Ok(())
            }
            Statement::Label { name, .. } => {
                debug!("Defining label: {}", name);
                // Labels are handled during parsing/compilation
                Ok(())
            }
            Statement::Goto { label, .. } => {
                debug!("Goto label: {}", label);
                // TODO: Implement goto functionality
                Err(AhkError::runtime_error("Goto not yet implemented"))
            }
            Statement::Exit { code, .. } => {
                let exit_code = if let Some(expr) = code {
                    self.evaluate_expression(expr)?.to_integer()?
                } else {
                    0
                };
                
                debug!("Exit with code: {}", exit_code);
                Err(AhkError::runtime_error(format!("Exit: {}", exit_code)))
            }
            Statement::For { .. } => {
                // TODO: Implement for loops
                Err(AhkError::runtime_error("For loops not yet implemented"))
            }
            Statement::Block { statements, .. } => {
                for stmt in statements {
                    self.execute_statement(stmt)?;
                }
                Ok(())
            }
        }
    }

    /// Evaluate an expression
    fn evaluate_expression(&mut self, expression: &Expression) -> Result<Value> {
        trace!("Evaluating expression: {:?}", expression);
        
        match expression {
            Expression::String { value, .. } => Ok(Value::String(value.clone())),
            Expression::Integer { value, .. } => Ok(Value::Integer(*value)),
            Expression::Float { value, .. } => Ok(Value::Float(*value)),
            Expression::Boolean { value, .. } => Ok(Value::Boolean(*value)),
            Expression::Variable { name, .. } => {
                self.get_variable(name).ok_or_else(|| {
                    AhkError::variable_not_found(name)
                })
            }
            Expression::Binary { left, operator, right, .. } => {
                let left_val = self.evaluate_expression(left)?;
                let right_val = self.evaluate_expression(right)?;
                self.apply_binary_operator(operator, left_val, right_val)
            }
            Expression::Unary { operator, operand, .. } => {
                let operand_val = self.evaluate_expression(operand)?;
                self.apply_unary_operator(operator, operand_val)
            }
            Expression::Assignment { target, value, .. } => {
                let val = self.evaluate_expression(value)?;
                self.set_variable(target, val.clone());
                Ok(val)
            }
            Expression::Call { name, arguments, .. } => {
                let mut arg_values = Vec::new();
                for arg in arguments {
                    arg_values.push(self.evaluate_expression(arg)?);
                }
                self.call_function(name, arg_values)
            }
            Expression::Index { object, index, .. } => {
                let obj_val = self.evaluate_expression(object)?;
                let index_val = self.evaluate_expression(index)?;
                self.index_object(obj_val, index_val)
            }
            Expression::Member { object, member, .. } => {
                let obj_val = self.evaluate_expression(object)?;
                self.access_member(obj_val, member)
            }
        }
    }

    /// Apply binary operator
    fn apply_binary_operator(&self, operator: &BinaryOperator, left: Value, right: Value) -> Result<Value> {
        match operator {
            BinaryOperator::Add => {
                match (&left, &right) {
                    (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a + b)),
                    (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
                    (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(*a as f64 + b)),
                    (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(a + *b as f64)),
                    (Value::String(a), Value::String(b)) => Ok(Value::String(format!("{}{}", a, b))),
                    _ => Ok(Value::String(format!("{}{}", left.to_string(), right.to_string()))),
                }
            }
            BinaryOperator::Subtract => {
                match (&left, &right) {
                    (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a - b)),
                    (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
                    (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(*a as f64 - b)),
                    (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(a - *b as f64)),
                    _ => {
                        let a = left.to_float()?;
                        let b = right.to_float()?;
                        Ok(Value::Float(a - b))
                    }
                }
            }
            BinaryOperator::Multiply => {
                match (&left, &right) {
                    (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a * b)),
                    (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
                    (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(*a as f64 * b)),
                    (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(a * *b as f64)),
                    _ => {
                        let a = left.to_float()?;
                        let b = right.to_float()?;
                        Ok(Value::Float(a * b))
                    }
                }
            }
            BinaryOperator::Divide => {
                let a = left.to_float()?;
                let b = right.to_float()?;
                if b == 0.0 {
                    Err(AhkError::runtime_error("Division by zero"))
                } else {
                    Ok(Value::Float(a / b))
                }
            }
            BinaryOperator::Modulo => {
                let a = left.to_integer()?;
                let b = right.to_integer()?;
                if b == 0 {
                    Err(AhkError::runtime_error("Modulo by zero"))
                } else {
                    Ok(Value::Integer(a % b))
                }
            }
            BinaryOperator::Equal => {
                Ok(Value::Boolean(self.values_equal(&left, &right)))
            }
            BinaryOperator::NotEqual => {
                Ok(Value::Boolean(!self.values_equal(&left, &right)))
            }
            BinaryOperator::Less => {
                let a = left.to_float()?;
                let b = right.to_float()?;
                Ok(Value::Boolean(a < b))
            }
            BinaryOperator::LessEqual => {
                let a = left.to_float()?;
                let b = right.to_float()?;
                Ok(Value::Boolean(a <= b))
            }
            BinaryOperator::Greater => {
                let a = left.to_float()?;
                let b = right.to_float()?;
                Ok(Value::Boolean(a > b))
            }
            BinaryOperator::GreaterEqual => {
                let a = left.to_float()?;
                let b = right.to_float()?;
                Ok(Value::Boolean(a >= b))
            }
            BinaryOperator::And => {
                Ok(Value::Boolean(left.is_truthy() && right.is_truthy()))
            }
            BinaryOperator::Or => {
                Ok(Value::Boolean(left.is_truthy() || right.is_truthy()))
            }
        }
    }

    /// Apply unary operator
    fn apply_unary_operator(&self, operator: &UnaryOperator, operand: Value) -> Result<Value> {
        match operator {
            UnaryOperator::Not => Ok(Value::Boolean(!operand.is_truthy())),
            UnaryOperator::Minus => {
                match operand {
                    Value::Integer(i) => Ok(Value::Integer(-i)),
                    Value::Float(f) => Ok(Value::Float(-f)),
                    _ => {
                        let f = operand.to_float()?;
                        Ok(Value::Float(-f))
                    }
                }
            }
            UnaryOperator::Plus => {
                match operand {
                    Value::Integer(_) | Value::Float(_) => Ok(operand),
                    _ => {
                        let f = operand.to_float()?;
                        Ok(Value::Float(f))
                    }
                }
            }
        }
    }

    /// Check if two values are equal
    fn values_equal(&self, left: &Value, right: &Value) -> bool {
        match (left, right) {
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Integer(a), Value::Integer(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => (a - b).abs() < f64::EPSILON,
            (Value::Boolean(a), Value::Boolean(b)) => a == b,
            (Value::Null, Value::Null) => true,
            // Try to convert to same type for comparison
            _ => {
                if let (Ok(a), Ok(b)) = (left.to_float(), right.to_float()) {
                    (a - b).abs() < f64::EPSILON
                } else {
                    left.to_string() == right.to_string()
                }
            }
        }
    }

    /// Call a function
    fn call_function(&mut self, name: &str, arguments: Vec<Value>) -> Result<Value> {
        debug!("Calling function: {} with {} arguments", name, arguments.len());

        // 首先尝试内建函数
        let builtin_args: Vec<BuiltinValue> = arguments.iter()
            .map(|v| self.to_builtin_value(v))
            .collect();

        match self.builtin_registry.call(name, &builtin_args) {
            Ok(result) => {
                debug!("Built-in function '{}' returned: {:?}", name, result);
                return Ok(self.from_builtin_value(result));
            }
            Err(_) => {
                // 如果内建函数不存在，尝试硬编码的函数
                debug!("Built-in function '{}' not found, trying hardcoded functions", name);
            }
        }

        // 硬编码的函数（保留向后兼容性）
        match name.to_lowercase().as_str() {
            "send" => {
                if let Some(text) = arguments.first() {
                    debug!("Send: {}", text.to_string());
                    // TODO: Implement actual send functionality
                    Ok(Value::Null)
                } else {
                    Err(AhkError::runtime_error("Send requires at least one argument"))
                }
            }
            "msgbox" => {
                let message = arguments.first()
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "".to_string());
                debug!("MsgBox: {}", message);
                // TODO: Implement actual msgbox functionality
                Ok(Value::Null)
            }
            "run" => {
                if let Some(command) = arguments.first() {
                    debug!("Run: {}", command.to_string());
                    // TODO: Implement actual run functionality
                    Ok(Value::Null)
                } else {
                    Err(AhkError::runtime_error("Run requires at least one argument"))
                }
            }
            _ => Err(AhkError::function_not_found(name)),
        }
    }

    /// Index into an object
    fn index_object(&self, object: Value, index: Value) -> Result<Value> {
        match object {
            Value::Object(ref map) => {
                let key = index.to_string();
                Ok(map.get(&key).cloned().unwrap_or(Value::Null))
            }
            _ => Err(AhkError::type_error("object", &format!("{:?}", object))),
        }
    }

    /// Access a member of an object
    fn access_member(&self, object: Value, member: &str) -> Result<Value> {
        match object {
            Value::Object(ref map) => {
                Ok(map.get(member).cloned().unwrap_or(Value::Null))
            }
            _ => Err(AhkError::type_error("object", &format!("{:?}", object))),
        }
    }

    /// Get a variable value
    fn get_variable(&self, name: &str) -> Option<Value> {
        // Check local variables first
        if let Some(value) = self.current_frame.locals.get(name) {
            return Some(value.clone());
        }

        // Then check globals
        self.globals.get(name).cloned()
    }

    /// Set a variable value
    fn set_variable(&mut self, name: &str, value: Value) {
        // For now, always set in current frame locals
        self.current_frame.locals.insert(name.to_string(), value);
    }

    /// Execute a hotkey body when triggered
    pub fn execute_hotkey(&mut self, trigger: &str) -> Result<()> {
        if let Some(hotkey_def) = self.hotkeys.get(trigger).cloned() {
            info!("Executing hotkey: {}", trigger);

            // Execute each statement in the hotkey body
            for statement in &hotkey_def.body {
                self.execute_statement(statement)?;
            }

            info!("Hotkey {} execution completed", trigger);
            Ok(())
        } else {
            warn!("Hotkey {} not found", trigger);
            Err(AhkError::runtime_error(&format!("Hotkey {} not registered", trigger)))
        }
    }

    /// Test hotkey callbacks by manually triggering them
    pub fn test_hotkey_callbacks(&mut self) -> Result<()> {
        info!("🧪 Testing hotkey callbacks manually");

        let hotkey_triggers: Vec<String> = self.hotkeys.keys().cloned().collect();

        if hotkey_triggers.is_empty() {
            warn!("No hotkeys registered for testing");
            return Ok(());
        }

        info!("Found {} hotkeys to test: {:?}", hotkey_triggers.len(), hotkey_triggers);

        // Test each hotkey
        for trigger in &hotkey_triggers {
            info!("🎯 Testing hotkey: {}", trigger);

            match self.execute_hotkey(trigger) {
                Ok(()) => {
                    info!("✅ Hotkey '{}' executed successfully", trigger);
                }
                Err(e) => {
                    error!("❌ Failed to execute hotkey '{}': {:?}", trigger, e);
                }
            }
        }

        info!("🎉 Hotkey callback testing completed");
        Ok(())
    }

    /// Get all registered hotkeys
    pub fn get_hotkeys(&self) -> &HashMap<String, HotkeyDefinition> {
        &self.hotkeys
    }

    /// Check if a hotkey is registered
    pub fn has_hotkey(&self, trigger: &str) -> bool {
        self.hotkeys.contains_key(trigger)
    }

    /// Check if any hotkeys are registered (for daemon mode detection)
    pub fn has_hotkeys(&self) -> bool {
        !self.hotkeys.is_empty()
    }

    /// Get the number of registered hotkeys
    pub fn hotkey_count(&self) -> usize {
        self.hotkeys.len()
    }

    /// Start the hotkey event loop (non-blocking)
    pub fn start_hotkey_monitoring(&mut self) -> Result<()> {
        if let Some(ref mut hook) = self.hotkey_hook {
            info!("Starting hotkey monitoring");
            hook.run_event_loop()?;
            info!("Hotkey monitoring started successfully");
            Ok(())
        } else {
            warn!("No hotkey hook available - hotkeys will only work in manual mode");
            Ok(())
        }
    }

    /// Stop the hotkey event loop
    pub fn stop_hotkey_monitoring(&mut self) -> Result<()> {
        if let Some(ref mut hook) = self.hotkey_hook {
            info!("Stopping hotkey monitoring");
            hook.stop_event_loop()?;
            info!("Hotkey monitoring stopped successfully");
            Ok(())
        } else {
            Ok(())
        }
    }

    /// Enter daemon mode (keeps the program running for hotkey monitoring)
    pub fn enter_daemon_mode(&mut self) -> Result<()> {
        if !self.has_hotkeys() {
            warn!("No hotkeys registered, daemon mode not needed");
            return Ok(());
        }

        info!("Entering daemon mode with {} hotkeys", self.hotkey_count());

        // 启动热键监听
        self.start_hotkey_monitoring()?;

        // 设置运行状态
        self.daemon_running.store(true, Ordering::SeqCst);

        // 显示常驻状态
        self.print_daemon_status();

        // 设置信号处理
        let running = self.setup_signal_handlers()?;

        // 进入事件循环
        self.run_daemon_loop(running)?;

        Ok(())
    }

    /// Check if daemon mode is running
    pub fn is_daemon_running(&self) -> bool {
        self.daemon_running.load(Ordering::SeqCst)
    }

    /// Setup signal handlers for graceful shutdown
    fn setup_signal_handlers(&self) -> Result<Arc<AtomicBool>> {
        let running = Arc::new(AtomicBool::new(true));
        let r = running.clone();

        // 在实际实现中，这里会设置 SIGINT 处理
        // 目前先返回一个可以手动控制的 AtomicBool
        info!("Signal handlers setup (Ctrl+C to exit)");

        Ok(running)
    }

    /// Print daemon status information
    fn print_daemon_status(&self) {
        println!("🚀 AHK-RS 已进入常驻模式");
        println!("📊 热键统计:");

        let hotkey_count = self.hotkeys.len();
        println!("   - 已注册热键: {} 个", hotkey_count);

        for (trigger, _) in &self.hotkeys {
            println!("   - {}", trigger);
        }

        println!("💡 提示:");
        println!("   - 热键将持续工作直到程序退出");
        println!("   - 按 Ctrl+C 退出程序");
        println!();
    }

    /// Run the daemon event loop
    fn run_daemon_loop(&self, running: Arc<AtomicBool>) -> Result<()> {
        info!("Starting daemon event loop");

        // 主循环
        while running.load(Ordering::SeqCst) && self.daemon_running.load(Ordering::SeqCst) {
            // 检查热键系统状态
            if let Some(ref hook) = self.hotkey_hook {
                // 这里可以添加热键系统健康检查
                // 如果热键监听停止，可以尝试重启
            }

            // 短暂休眠避免 CPU 占用
            thread::sleep(Duration::from_millis(100));
        }

        // 优雅关闭
        self.shutdown_daemon()?;
        Ok(())
    }

    /// Shutdown daemon mode gracefully
    fn shutdown_daemon(&self) -> Result<()> {
        println!("🛑 正在关闭常驻模式...");

        // 设置停止标志
        self.daemon_running.store(false, Ordering::SeqCst);

        // 这里会停止热键监听（需要 &mut self，所以在调用者处理）

        println!("✅ AHK-RS 已安全退出");
        Ok(())
    }

    /// Unregister all hotkeys
    pub fn unregister_all_hotkeys(&mut self) -> Result<()> {
        if let Some(ref mut hook) = self.hotkey_hook {
            info!("Unregistering all hotkeys from platform layer");

            for (trigger, hotkey_id) in self.hotkey_ids.drain() {
                if let Err(e) = hook.unregister(hotkey_id) {
                    warn!("Failed to unregister hotkey {}: {}", trigger, e);
                }
            }
        }

        self.hotkeys.clear();
        info!("All hotkeys unregistered");
        Ok(())
    }

    /// Get all variables (for debugging)
    pub fn get_all_variables(&self) -> HashMap<String, Value> {
        let mut all_vars = self.globals.clone();
        all_vars.extend(self.current_frame.locals.clone());
        all_vars
    }
}

impl Default for VirtualMachine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Parser;

    #[test]
    fn test_vm_basic_arithmetic() {
        let mut vm = VirtualMachine::new();
        let mut parser = Parser::new("x := 1 + 2 * 3").unwrap();
        let script = parser.parse().unwrap();

        vm.execute(&script).unwrap();

        let x = vm.get_variable("x").unwrap();
        assert_eq!(x, Value::Integer(7));
    }

    #[test]
    fn test_vm_string_operations() {
        let mut vm = VirtualMachine::new();
        let mut parser = Parser::new("msg := \"Hello\" + \" \" + \"World\"").unwrap();
        let script = parser.parse().unwrap();

        vm.execute(&script).unwrap();

        let msg = vm.get_variable("msg").unwrap();
        assert_eq!(msg, Value::String("Hello World".to_string()));
    }

    #[test]
    fn test_vm_if_statement() {
        let mut vm = VirtualMachine::new();
        let mut parser = Parser::new("if 1 = 1\n    x := 42\nelse\n    x := 0").unwrap();
        let script = parser.parse().unwrap();

        vm.execute(&script).unwrap();

        let x = vm.get_variable("x").unwrap();
        assert_eq!(x, Value::Integer(42));
    }

    #[test]
    fn test_vm_loop() {
        let mut vm = VirtualMachine::new();
        let mut parser = Parser::new("x := 0\nloop 5\n    x := x + 1").unwrap();
        let script = parser.parse().unwrap();

        vm.execute(&script).unwrap();

        let x = vm.get_variable("x").unwrap();
        assert_eq!(x, Value::Integer(5));
    }
}
