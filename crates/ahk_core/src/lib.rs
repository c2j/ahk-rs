//! AHK Core - Lexer, Parser, and VM for AutoHotkey scripts
//!
//! This crate provides the core functionality for parsing and executing
//! AutoHotkey scripts in a cross-platform manner.

pub mod lexer;
pub mod parser;
pub mod ast;
pub mod vm;
pub mod error;

pub use error::{AhkError, Result};
pub use lexer::{Lexer, Token, TokenType};
pub use parser::{Parser, ParseResult};
pub use ast::*;
pub use vm::{VirtualMachine, Value};
