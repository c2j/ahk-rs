//! Error types for AHK Core

use thiserror::Error;

/// Result type alias for AHK operations
pub type Result<T> = std::result::Result<T, AhkError>;

/// Main error type for AHK operations
#[derive(Error, Debug)]
pub enum AhkError {
    /// Lexical analysis errors
    #[error("Lexer error at line {line}, column {column}: {message}")]
    LexerError {
        line: usize,
        column: usize,
        message: String,
    },

    /// Parsing errors
    #[error("Parse error at line {line}, column {column}: {message}")]
    ParseError {
        line: usize,
        column: usize,
        message: String,
    },

    /// Runtime errors
    #[error("Runtime error: {message}")]
    RuntimeError { message: String },

    /// Type errors
    #[error("Type error: expected {expected}, found {found}")]
    TypeError { expected: String, found: String },

    /// Variable not found
    #[error("Variable '{name}' not found")]
    VariableNotFound { name: String },

    /// Function not found
    #[error("Function '{name}' not found")]
    FunctionNotFound { name: String },

    /// Invalid operation
    #[error("Invalid operation: {message}")]
    InvalidOperation { message: String },

    /// I/O errors
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),

    /// Platform-specific errors
    #[error("Platform error: {message}")]
    PlatformError { message: String },
}

impl AhkError {
    /// Create a new lexer error
    pub fn lexer_error(line: usize, column: usize, message: impl Into<String>) -> Self {
        Self::LexerError {
            line,
            column,
            message: message.into(),
        }
    }

    /// Create a new parse error
    pub fn parse_error(line: usize, column: usize, message: impl Into<String>) -> Self {
        Self::ParseError {
            line,
            column,
            message: message.into(),
        }
    }

    /// Create a new runtime error
    pub fn runtime_error(message: impl Into<String>) -> Self {
        Self::RuntimeError {
            message: message.into(),
        }
    }

    /// Create a new type error
    pub fn type_error(expected: impl Into<String>, found: impl Into<String>) -> Self {
        Self::TypeError {
            expected: expected.into(),
            found: found.into(),
        }
    }

    /// Create a variable not found error
    pub fn variable_not_found(name: impl Into<String>) -> Self {
        Self::VariableNotFound {
            name: name.into(),
        }
    }

    /// Create a function not found error
    pub fn function_not_found(name: impl Into<String>) -> Self {
        Self::FunctionNotFound {
            name: name.into(),
        }
    }

    /// Create an invalid operation error
    pub fn invalid_operation(message: impl Into<String>) -> Self {
        Self::InvalidOperation {
            message: message.into(),
        }
    }

    /// Create a platform error
    pub fn platform_error(message: impl Into<String>) -> Self {
        Self::PlatformError {
            message: message.into(),
        }
    }
}

/// Convert platform errors to AHK errors
impl From<ahk_platform::PlatformError> for AhkError {
    fn from(err: ahk_platform::PlatformError) -> Self {
        Self::PlatformError {
            message: err.to_string(),
        }
    }
}
