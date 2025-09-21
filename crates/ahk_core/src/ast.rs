//! Abstract Syntax Tree definitions for AutoHotkey

use crate::lexer::Position;

/// A complete AutoHotkey script
#[derive(Debug, Clone, PartialEq)]
pub struct Script {
    pub statements: Vec<Statement>,
}

/// Top-level statements in an AutoHotkey script
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    /// Hotkey definition: ^j::
    Hotkey {
        trigger: String,
        body: Vec<Statement>,
        position: Position,
    },
    /// Hotstring definition: ::btw::by the way
    Hotstring {
        trigger: String,
        replacement: String,
        position: Position,
    },
    /// Label definition: MyLabel:
    Label {
        name: String,
        position: Position,
    },
    /// Expression statement
    Expression(Expression),
    /// Control flow statements
    If {
        condition: Expression,
        then_body: Vec<Statement>,
        else_body: Option<Vec<Statement>>,
        position: Position,
    },
    Loop {
        count: Option<Expression>,
        body: Vec<Statement>,
        position: Position,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
        position: Position,
    },
    For {
        variable: String,
        iterable: Expression,
        body: Vec<Statement>,
        position: Position,
    },
    /// Jump statements
    Break { position: Position },
    Continue { position: Position },
    Return {
        value: Option<Expression>,
        position: Position,
    },
    Exit {
        code: Option<Expression>,
        position: Position,
    },
    Goto {
        label: String,
        position: Position,
    },
    /// Block statement
    Block {
        statements: Vec<Statement>,
        position: Position,
    },
}

/// Expressions in AutoHotkey
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    /// Literals
    String {
        value: String,
        position: Position,
    },
    Integer {
        value: i64,
        position: Position,
    },
    Float {
        value: f64,
        position: Position,
    },
    Boolean {
        value: bool,
        position: Position,
    },
    /// Variable reference
    Variable {
        name: String,
        position: Position,
    },
    /// Binary operations
    Binary {
        left: Box<Expression>,
        operator: BinaryOperator,
        right: Box<Expression>,
        position: Position,
    },
    /// Unary operations
    Unary {
        operator: UnaryOperator,
        operand: Box<Expression>,
        position: Position,
    },
    /// Function call
    Call {
        name: String,
        arguments: Vec<Expression>,
        position: Position,
    },
    /// Assignment
    Assignment {
        target: String,
        value: Box<Expression>,
        position: Position,
    },
    /// Array/object access
    Index {
        object: Box<Expression>,
        index: Box<Expression>,
        position: Position,
    },
    /// Member access
    Member {
        object: Box<Expression>,
        member: String,
        position: Position,
    },
}

/// Binary operators
#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOperator {
    // Arithmetic
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    // Comparison
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    // Logical
    And,
    Or,
}

/// Unary operators
#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOperator {
    Not,
    Minus,
    Plus,
}

impl Expression {
    /// Get the position of this expression
    pub fn position(&self) -> Position {
        match self {
            Expression::String { position, .. } => *position,
            Expression::Integer { position, .. } => *position,
            Expression::Float { position, .. } => *position,
            Expression::Boolean { position, .. } => *position,
            Expression::Variable { position, .. } => *position,
            Expression::Binary { position, .. } => *position,
            Expression::Unary { position, .. } => *position,
            Expression::Call { position, .. } => *position,
            Expression::Assignment { position, .. } => *position,
            Expression::Index { position, .. } => *position,
            Expression::Member { position, .. } => *position,
        }
    }
}

impl Statement {
    /// Get the position of this statement
    pub fn position(&self) -> Position {
        match self {
            Statement::Hotkey { position, .. } => *position,
            Statement::Hotstring { position, .. } => *position,
            Statement::Label { position, .. } => *position,
            Statement::Expression(expr) => expr.position(),
            Statement::If { position, .. } => *position,
            Statement::Loop { position, .. } => *position,
            Statement::While { position, .. } => *position,
            Statement::For { position, .. } => *position,
            Statement::Break { position } => *position,
            Statement::Continue { position } => *position,
            Statement::Return { position, .. } => *position,
            Statement::Exit { position, .. } => *position,
            Statement::Goto { position, .. } => *position,
            Statement::Block { position, .. } => *position,
        }
    }
}

impl BinaryOperator {
    /// Get the precedence of this operator (higher number = higher precedence)
    pub fn precedence(&self) -> u8 {
        match self {
            BinaryOperator::Or => 1,
            BinaryOperator::And => 2,
            BinaryOperator::Equal | BinaryOperator::NotEqual => 3,
            BinaryOperator::Less | BinaryOperator::LessEqual 
            | BinaryOperator::Greater | BinaryOperator::GreaterEqual => 4,
            BinaryOperator::Add | BinaryOperator::Subtract => 5,
            BinaryOperator::Multiply | BinaryOperator::Divide | BinaryOperator::Modulo => 6,
        }
    }

    /// Check if this operator is left-associative
    pub fn is_left_associative(&self) -> bool {
        true // All our operators are left-associative
    }
}

impl std::fmt::Display for BinaryOperator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinaryOperator::Add => write!(f, "+"),
            BinaryOperator::Subtract => write!(f, "-"),
            BinaryOperator::Multiply => write!(f, "*"),
            BinaryOperator::Divide => write!(f, "/"),
            BinaryOperator::Modulo => write!(f, "mod"),
            BinaryOperator::Equal => write!(f, "="),
            BinaryOperator::NotEqual => write!(f, "!="),
            BinaryOperator::Less => write!(f, "<"),
            BinaryOperator::LessEqual => write!(f, "<="),
            BinaryOperator::Greater => write!(f, ">"),
            BinaryOperator::GreaterEqual => write!(f, ">="),
            BinaryOperator::And => write!(f, "and"),
            BinaryOperator::Or => write!(f, "or"),
        }
    }
}

impl std::fmt::Display for UnaryOperator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnaryOperator::Not => write!(f, "not"),
            UnaryOperator::Minus => write!(f, "-"),
            UnaryOperator::Plus => write!(f, "+"),
        }
    }
}
