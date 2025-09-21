//! Lexical analysis for AutoHotkey scripts

use crate::error::{AhkError, Result};
use std::fmt;

/// Position information for tokens
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

impl Position {
    pub fn new(line: usize, column: usize, offset: usize) -> Self {
        Self { line, column, offset }
    }
}

/// Token types in AutoHotkey
#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // Literals
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Identifier(String),

    // Keywords
    If,
    Else,
    Loop,
    While,
    For,
    Break,
    Continue,
    Return,
    Exit,
    Goto,

    // Operators
    Assign,           // :=
    Equal,            // =
    NotEqual,         // !=
    Less,             // <
    LessEqual,        // <=
    Greater,          // >
    GreaterEqual,     // >=
    Plus,             // +
    Minus,            // -
    Multiply,         // *
    Divide,           // /
    Modulo,           // mod
    And,              // and
    Or,               // or
    Not,              // not

    // Punctuation
    LeftParen,        // (
    RightParen,       // )
    LeftBrace,        // {
    RightBrace,       // }
    LeftBracket,      // [
    RightBracket,     // ]
    Comma,            // ,
    Dot,              // .
    Semicolon,        // ;
    Colon,            // :
    DoubleColon,      // ::

    // Special
    Hotkey(String),   // ^j, !a, etc.
    AdvancedHotkey {  // ~^j, *!a, $^+t, etc.
        hotkey: String,
        options: Vec<String>,
    },
    Hotstring(String), // ::btw::
    Label(String),    // Label:
    Comment(String),  // ; comment
    Newline,
    Eof,
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenType::String(s) => write!(f, "\"{}\"", s),
            TokenType::Integer(i) => write!(f, "{}", i),
            TokenType::Float(fl) => write!(f, "{}", fl),
            TokenType::Boolean(b) => write!(f, "{}", b),
            TokenType::Identifier(id) => write!(f, "{}", id),
            TokenType::If => write!(f, "if"),
            TokenType::Else => write!(f, "else"),
            TokenType::Loop => write!(f, "loop"),
            TokenType::While => write!(f, "while"),
            TokenType::For => write!(f, "for"),
            TokenType::Break => write!(f, "break"),
            TokenType::Continue => write!(f, "continue"),
            TokenType::Return => write!(f, "return"),
            TokenType::Exit => write!(f, "exit"),
            TokenType::Goto => write!(f, "goto"),
            TokenType::Assign => write!(f, ":="),
            TokenType::Equal => write!(f, "="),
            TokenType::NotEqual => write!(f, "!="),
            TokenType::Less => write!(f, "<"),
            TokenType::LessEqual => write!(f, "<="),
            TokenType::Greater => write!(f, ">"),
            TokenType::GreaterEqual => write!(f, ">="),
            TokenType::Plus => write!(f, "+"),
            TokenType::Minus => write!(f, "-"),
            TokenType::Multiply => write!(f, "*"),
            TokenType::Divide => write!(f, "/"),
            TokenType::Modulo => write!(f, "mod"),
            TokenType::And => write!(f, "and"),
            TokenType::Or => write!(f, "or"),
            TokenType::Not => write!(f, "not"),
            TokenType::LeftParen => write!(f, "("),
            TokenType::RightParen => write!(f, ")"),
            TokenType::LeftBrace => write!(f, "{{"),
            TokenType::RightBrace => write!(f, "}}"),
            TokenType::LeftBracket => write!(f, "["),
            TokenType::RightBracket => write!(f, "]"),
            TokenType::Comma => write!(f, ","),
            TokenType::Dot => write!(f, "."),
            TokenType::Semicolon => write!(f, ";"),
            TokenType::Colon => write!(f, ":"),
            TokenType::DoubleColon => write!(f, "::"),
            TokenType::Hotkey(h) => write!(f, "hotkey({})", h),
            TokenType::AdvancedHotkey { hotkey, options } => {
                write!(f, "advanced_hotkey({}, options: {:?})", hotkey, options)
            },
            TokenType::Hotstring(h) => write!(f, "hotstring({})", h),
            TokenType::Label(l) => write!(f, "label({})", l),
            TokenType::Comment(c) => write!(f, "; {}", c),
            TokenType::Newline => write!(f, "\\n"),
            TokenType::Eof => write!(f, "EOF"),
        }
    }
}

/// A token with position information
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub token_type: TokenType,
    pub position: Position,
}

impl Token {
    pub fn new(token_type: TokenType, position: Position) -> Self {
        Self { token_type, position }
    }
}

/// Lexer for AutoHotkey scripts
pub struct Lexer {
    input: Vec<char>,
    position: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    /// Create a new lexer for the given input
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            position: 0,
            line: 1,
            column: 1,
        }
    }

    /// Get the current position
    fn current_position(&self) -> Position {
        Position::new(self.line, self.column, self.position)
    }

    /// Peek at the current character without consuming it
    fn peek(&self) -> Option<char> {
        self.input.get(self.position).copied()
    }

    /// Peek at the character at the given offset
    fn peek_offset(&self, offset: usize) -> Option<char> {
        self.input.get(self.position + offset).copied()
    }

    /// Advance to the next character
    fn advance(&mut self) -> Option<char> {
        if let Some(ch) = self.input.get(self.position) {
            self.position += 1;
            if *ch == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
            Some(*ch)
        } else {
            None
        }
    }

    /// Skip whitespace (except newlines)
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() && ch != '\n' && ch != '\r' {
                self.advance();
            } else {
                break;
            }
        }
    }

    /// Check if a character is valid for an identifier
    fn is_identifier_char(ch: char) -> bool {
        ch.is_alphanumeric() || ch == '_'
    }

    /// Check if a character is a modifier key
    fn is_modifier_char(ch: char) -> bool {
        matches!(ch, '^' | '!' | '+' | '#')
    }

    /// Check if identifier is a function key
    fn is_function_key(identifier: &str) -> bool {
        let lower = identifier.to_lowercase();
        matches!(lower.as_str(),
            "f1" | "f2" | "f3" | "f4" | "f5" | "f6" |
            "f7" | "f8" | "f9" | "f10" | "f11" | "f12" |
            "space" | "enter" | "tab" | "escape" | "backspace" |
            "delete" | "insert" | "home" | "end" | "pageup" | "pagedown"
        )
    }

    /// Parse hotkey with advanced modifiers like ~, *, $, UP
    fn parse_advanced_hotkey(&mut self, hotkey_str: &str) -> TokenType {
        let mut options = Vec::new();
        let mut remaining = hotkey_str;

        // 解析前缀修饰符
        while !remaining.is_empty() {
            match remaining.chars().next().unwrap() {
                '~' => {
                    options.push("passthrough".to_string());
                    remaining = &remaining[1..];
                }
                '*' => {
                    options.push("wildcard".to_string());
                    remaining = &remaining[1..];
                }
                '$' => {
                    options.push("use_hook".to_string());
                    remaining = &remaining[1..];
                }
                _ => break,
            }
        }

        // 检查 UP 修饰符
        if remaining.to_lowercase().ends_with(" up") {
            options.push("on_release".to_string());
            remaining = &remaining[..remaining.len() - 3].trim();
        }

        // 构建带选项的热键token
        if options.is_empty() {
            TokenType::Hotkey(hotkey_str.to_string())
        } else {
            TokenType::AdvancedHotkey {
                hotkey: remaining.to_string(),
                options,
            }
        }
    }

    /// Tokenize the entire input
    pub fn tokenize(&mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();
        
        loop {
            let token = self.next_token()?;
            let is_eof = matches!(token.token_type, TokenType::Eof);
            tokens.push(token);
            if is_eof {
                break;
            }
        }
        
        Ok(tokens)
    }

    /// Get the next token
    pub fn next_token(&mut self) -> Result<Token> {
        self.skip_whitespace();

        let position = self.current_position();

        match self.peek() {
            None => Ok(Token::new(TokenType::Eof, position)),
            Some('\n') | Some('\r') => {
                self.advance();
                if self.peek() == Some('\n') {
                    self.advance(); // Handle \r\n
                }
                Ok(Token::new(TokenType::Newline, position))
            }
            Some(';') => self.read_comment(),
            Some('"') => self.read_string(),
            Some('\'') => self.read_string(),
            Some(ch) if ch.is_ascii_digit() => self.read_number(),
            Some(ch) if ch.is_alphabetic() || ch == '_' => self.read_identifier_or_keyword(),
            Some(':') => self.read_colon_or_assign(),
            Some('=') => self.read_equal(),
            Some('!') => self.read_not_equal_or_modifier(),
            Some('<') => self.read_less_or_less_equal(),
            Some('>') => self.read_greater_or_greater_equal(),
            Some('+') => self.read_plus_or_modifier(),
            Some('-') => self.read_minus(),
            Some('*') => self.read_multiply(),
            Some('/') => self.read_divide(),
            Some('(') => {
                self.advance();
                Ok(Token::new(TokenType::LeftParen, position))
            }
            Some(')') => {
                self.advance();
                Ok(Token::new(TokenType::RightParen, position))
            }
            Some('{') => {
                self.advance();
                Ok(Token::new(TokenType::LeftBrace, position))
            }
            Some('}') => {
                self.advance();
                Ok(Token::new(TokenType::RightBrace, position))
            }
            Some('[') => {
                self.advance();
                Ok(Token::new(TokenType::LeftBracket, position))
            }
            Some(']') => {
                self.advance();
                Ok(Token::new(TokenType::RightBracket, position))
            }
            Some(',') => {
                self.advance();
                Ok(Token::new(TokenType::Comma, position))
            }
            Some('.') => {
                self.advance();
                Ok(Token::new(TokenType::Dot, position))
            }
            Some(ch) if Self::is_modifier_char(ch) => self.read_hotkey(),
            Some(ch) => Err(AhkError::lexer_error(
                position.line,
                position.column,
                format!("Unexpected character: '{}'", ch),
            )),
        }
    }

    /// Read a comment
    fn read_comment(&mut self) -> Result<Token> {
        let position = self.current_position();
        self.advance(); // consume ';'

        let mut comment = String::new();
        while let Some(ch) = self.peek() {
            if ch == '\n' || ch == '\r' {
                break;
            }
            comment.push(ch);
            self.advance();
        }

        Ok(Token::new(TokenType::Comment(comment.trim().to_string()), position))
    }

    /// Read a string literal
    fn read_string(&mut self) -> Result<Token> {
        let position = self.current_position();
        let quote_char = self.advance().unwrap(); // consume opening quote

        let mut string = String::new();
        let mut escaped = false;

        while let Some(ch) = self.peek() {
            if escaped {
                match ch {
                    'n' => string.push('\n'),
                    't' => string.push('\t'),
                    'r' => string.push('\r'),
                    '\\' => string.push('\\'),
                    '"' => string.push('"'),
                    '\'' => string.push('\''),
                    _ => {
                        string.push('\\');
                        string.push(ch);
                    }
                }
                escaped = false;
                self.advance();
            } else if ch == '\\' {
                escaped = true;
                self.advance();
            } else if ch == quote_char {
                self.advance(); // consume closing quote
                break;
            } else if ch == '\n' || ch == '\r' {
                return Err(AhkError::lexer_error(
                    position.line,
                    position.column,
                    "Unterminated string literal".to_string(),
                ));
            } else {
                string.push(ch);
                self.advance();
            }
        }

        Ok(Token::new(TokenType::String(string), position))
    }

    /// Read a number (integer or float)
    fn read_number(&mut self) -> Result<Token> {
        let position = self.current_position();
        let mut number = String::new();
        let mut is_float = false;

        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                number.push(ch);
                self.advance();
            } else if ch == '.' && !is_float {
                is_float = true;
                number.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        if is_float {
            match number.parse::<f64>() {
                Ok(f) => Ok(Token::new(TokenType::Float(f), position)),
                Err(_) => Err(AhkError::lexer_error(
                    position.line,
                    position.column,
                    format!("Invalid float literal: {}", number),
                )),
            }
        } else {
            match number.parse::<i64>() {
                Ok(i) => Ok(Token::new(TokenType::Integer(i), position)),
                Err(_) => Err(AhkError::lexer_error(
                    position.line,
                    position.column,
                    format!("Invalid integer literal: {}", number),
                )),
            }
        }
    }

    /// Read an identifier or keyword
    fn read_identifier_or_keyword(&mut self) -> Result<Token> {
        let position = self.current_position();
        let mut identifier = String::new();

        while let Some(ch) = self.peek() {
            if Self::is_identifier_char(ch) {
                identifier.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        // Check if this is a function key hotkey (F1::, F2::, etc.)
        if self.peek() == Some(':') && self.peek_offset(1) == Some(':') {
            if Self::is_function_key(&identifier) {
                // This is a function key hotkey, consume the ::
                self.advance(); // consume first ':'
                self.advance(); // consume second ':'
                return Ok(Token::new(TokenType::Hotkey(identifier), position));
            }
        }

        // Check for keywords
        let token_type = match identifier.to_lowercase().as_str() {
            "if" => TokenType::If,
            "else" => TokenType::Else,
            "loop" => TokenType::Loop,
            "while" => TokenType::While,
            "for" => TokenType::For,
            "break" => TokenType::Break,
            "continue" => TokenType::Continue,
            "return" => TokenType::Return,
            "exit" => TokenType::Exit,
            "goto" => TokenType::Goto,
            "and" => TokenType::And,
            "or" => TokenType::Or,
            "not" => TokenType::Not,
            "mod" => TokenType::Modulo,
            "true" => TokenType::Boolean(true),
            "false" => TokenType::Boolean(false),
            _ => TokenType::Identifier(identifier),
        };

        Ok(Token::new(token_type, position))
    }

    /// Read colon or assignment operator
    fn read_colon_or_assign(&mut self) -> Result<Token> {
        let position = self.current_position();
        self.advance(); // consume ':'

        if self.peek() == Some('=') {
            self.advance(); // consume '='
            Ok(Token::new(TokenType::Assign, position))
        } else if self.peek() == Some(':') {
            self.advance(); // consume second ':'
            // Check if this is a hotstring
            if let Some(ch) = self.peek() {
                if ch.is_alphabetic() {
                    return self.read_hotstring();
                }
            }
            Ok(Token::new(TokenType::DoubleColon, position))
        } else {
            Ok(Token::new(TokenType::Colon, position))
        }
    }

    /// Read equal or comparison operator
    fn read_equal(&mut self) -> Result<Token> {
        let position = self.current_position();
        self.advance(); // consume '='
        Ok(Token::new(TokenType::Equal, position))
    }

    /// Read not equal or modifier
    fn read_not_equal_or_modifier(&mut self) -> Result<Token> {
        let position = self.current_position();
        self.advance(); // consume '!'

        if self.peek() == Some('=') {
            self.advance(); // consume '='
            Ok(Token::new(TokenType::NotEqual, position))
        } else {
            // This is a modifier for hotkey
            self.read_hotkey_from_position(position)
        }
    }

    /// Read less than or less equal
    fn read_less_or_less_equal(&mut self) -> Result<Token> {
        let position = self.current_position();
        self.advance(); // consume '<'

        if self.peek() == Some('=') {
            self.advance(); // consume '='
            Ok(Token::new(TokenType::LessEqual, position))
        } else {
            Ok(Token::new(TokenType::Less, position))
        }
    }

    /// Read greater than or greater equal
    fn read_greater_or_greater_equal(&mut self) -> Result<Token> {
        let position = self.current_position();
        self.advance(); // consume '>'

        if self.peek() == Some('=') {
            self.advance(); // consume '='
            Ok(Token::new(TokenType::GreaterEqual, position))
        } else {
            Ok(Token::new(TokenType::Greater, position))
        }
    }

    /// Read plus or modifier
    fn read_plus_or_modifier(&mut self) -> Result<Token> {
        let position = self.current_position();

        // Check if this is part of a hotkey
        if self.is_hotkey_context() {
            self.read_hotkey_from_position(position)
        } else {
            self.advance(); // consume '+'
            Ok(Token::new(TokenType::Plus, position))
        }
    }

    /// Read minus
    fn read_minus(&mut self) -> Result<Token> {
        let position = self.current_position();
        self.advance(); // consume '-'
        Ok(Token::new(TokenType::Minus, position))
    }

    /// Read multiply
    fn read_multiply(&mut self) -> Result<Token> {
        let position = self.current_position();
        self.advance(); // consume '*'
        Ok(Token::new(TokenType::Multiply, position))
    }

    /// Read divide
    fn read_divide(&mut self) -> Result<Token> {
        let position = self.current_position();
        self.advance(); // consume '/'
        Ok(Token::new(TokenType::Divide, position))
    }

    /// Check if we're in a hotkey context
    fn is_hotkey_context(&self) -> bool {
        // Look ahead to see if this looks like a hotkey
        let mut pos = self.position;
        while pos < self.input.len() {
            match self.input.get(pos) {
                Some(ch) if Self::is_modifier_char(*ch) => pos += 1,
                Some(ch) if ch.is_alphanumeric() => {
                    // Check if followed by ::
                    pos += 1;
                    while pos < self.input.len() && self.input[pos].is_alphanumeric() {
                        pos += 1;
                    }
                    return pos + 1 < self.input.len()
                        && self.input[pos] == ':'
                        && self.input[pos + 1] == ':';
                }
                _ => break,
            }
        }
        false
    }

    /// Read a hotkey
    fn read_hotkey(&mut self) -> Result<Token> {
        let position = self.current_position();
        self.read_hotkey_from_position(position)
    }

    /// Read a hotkey from a specific position
    fn read_hotkey_from_position(&mut self, position: Position) -> Result<Token> {
        let mut hotkey = String::new();

        // Read modifiers and key
        while let Some(ch) = self.peek() {
            if Self::is_modifier_char(ch) || ch.is_alphanumeric() || ch == '_' || ch == '~' || ch == '*' || ch == '$' {
                hotkey.push(ch);
                self.advance();
            } else if ch == ':' && self.peek_offset(1) == Some(':') {
                self.advance(); // consume first ':'
                self.advance(); // consume second ':'
                break;
            } else if ch == ' ' {
                // 检查是否是 UP 修饰符
                if self.peek_string(3) == Some("UP".to_string()) {
                    hotkey.push_str(" UP");
                    self.advance(); // space
                    self.advance(); // U
                    self.advance(); // P
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        // 使用高级热键解析
        let token_type = self.parse_advanced_hotkey(&hotkey);
        Ok(Token::new(token_type, position))
    }

    /// Peek ahead for a string of specific length
    fn peek_string(&self, length: usize) -> Option<String> {
        if self.position + length > self.input.len() {
            return None;
        }

        let mut result = String::new();
        for i in 0..length {
            if let Some(ch) = self.input.get(self.position + i) {
                result.push(*ch);
            } else {
                return None;
            }
        }
        Some(result)
    }

    /// Read a hotstring
    fn read_hotstring(&mut self) -> Result<Token> {
        let position = self.current_position();
        let mut hotstring = String::new();

        // Read until we find another ::
        while let Some(ch) = self.peek() {
            if ch == ':' && self.peek_offset(1) == Some(':') {
                self.advance(); // consume first ':'
                self.advance(); // consume second ':'
                break;
            } else {
                hotstring.push(ch);
                self.advance();
            }
        }

        Ok(Token::new(TokenType::Hotstring(hotstring), position))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_tokens() {
        let mut lexer = Lexer::new("( ) { } [ ] , .");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 9); // 8 tokens + EOF
        assert!(matches!(tokens[0].token_type, TokenType::LeftParen));
        assert!(matches!(tokens[1].token_type, TokenType::RightParen));
        assert!(matches!(tokens[2].token_type, TokenType::LeftBrace));
        assert!(matches!(tokens[3].token_type, TokenType::RightBrace));
        assert!(matches!(tokens[4].token_type, TokenType::LeftBracket));
        assert!(matches!(tokens[5].token_type, TokenType::RightBracket));
        assert!(matches!(tokens[6].token_type, TokenType::Comma));
        assert!(matches!(tokens[7].token_type, TokenType::Dot));
        assert!(matches!(tokens[8].token_type, TokenType::Eof));
    }

    #[test]
    fn test_comment_and_colon() {
        let mut lexer = Lexer::new("; comment\n:");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 4); // comment + newline + colon + EOF
        assert!(matches!(tokens[0].token_type, TokenType::Comment(_)));
        assert!(matches!(tokens[1].token_type, TokenType::Newline));
        assert!(matches!(tokens[2].token_type, TokenType::Colon));
        assert!(matches!(tokens[3].token_type, TokenType::Eof));
    }

    #[test]
    fn test_string_literal() {
        let mut lexer = Lexer::new(r#""Hello, World!""#);
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 2); // string + EOF
        if let TokenType::String(s) = &tokens[0].token_type {
            assert_eq!(s, "Hello, World!");
        } else {
            panic!("Expected string token");
        }
    }

    #[test]
    fn test_numbers() {
        let mut lexer = Lexer::new("42 3.14");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 3); // int + float + EOF
        assert!(matches!(tokens[0].token_type, TokenType::Integer(42)));
        assert!(matches!(tokens[1].token_type, TokenType::Float(f) if (f - 3.14).abs() < f64::EPSILON));
    }

    #[test]
    fn test_keywords() {
        let mut lexer = Lexer::new("if else loop while");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 5); // 4 keywords + EOF
        assert!(matches!(tokens[0].token_type, TokenType::If));
        assert!(matches!(tokens[1].token_type, TokenType::Else));
        assert!(matches!(tokens[2].token_type, TokenType::Loop));
        assert!(matches!(tokens[3].token_type, TokenType::While));
    }

    #[test]
    fn test_hotkey() {
        let mut lexer = Lexer::new("^j::");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 2); // hotkey + EOF
        if let TokenType::Hotkey(h) = &tokens[0].token_type {
            assert_eq!(h, "^j");
        } else {
            panic!("Expected hotkey token");
        }
    }

    #[test]
    fn test_hotstring() {
        let mut lexer = Lexer::new("::btw::");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 2); // hotstring + EOF
        if let TokenType::Hotstring(h) = &tokens[0].token_type {
            assert_eq!(h, "btw");
        } else {
            panic!("Expected hotstring token");
        }
    }
}
