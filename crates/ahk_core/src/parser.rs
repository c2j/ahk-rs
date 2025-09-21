//! Parser for AutoHotkey scripts

use crate::{
    ast::*,
    error::{AhkError, Result},
    lexer::{Lexer, Token, TokenType, Position},
};

/// Parse result type
pub type ParseResult<T> = Result<T>;

/// Parser for AutoHotkey scripts
pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    /// Create a new parser from source code
    pub fn new(source: &str) -> Result<Self> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize()?;
        Ok(Self { tokens, current: 0 })
    }

    /// Create a parser from pre-tokenized input
    pub fn from_tokens(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }

    /// Parse the entire script
    pub fn parse(&mut self) -> ParseResult<Script> {
        let mut statements = Vec::new();
        
        while !self.is_at_end() {
            // Skip newlines and comments at the top level
            if self.match_token(&TokenType::Newline) {
                continue;
            }

            // Skip comments
            if matches!(self.peek().token_type, TokenType::Comment(_)) {
                self.advance();
                continue;
            }

            statements.push(self.parse_statement()?);
        }
        
        Ok(Script { statements })
    }

    /// Check if we're at the end of the token stream
    fn is_at_end(&self) -> bool {
        self.current >= self.tokens.len() || matches!(self.peek().token_type, TokenType::Eof)
    }

    /// Peek at the current token
    fn peek(&self) -> &Token {
        static EOF_TOKEN: Token = Token {
            token_type: TokenType::Eof,
            position: Position { line: 0, column: 0, offset: 0 },
        };
        self.tokens.get(self.current).unwrap_or(&EOF_TOKEN)
    }

    /// Peek at the previous token
    fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }

    /// Advance to the next token
    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    /// Check if the current token matches the given type
    fn check(&self, token_type: &TokenType) -> bool {
        if self.is_at_end() {
            false
        } else {
            std::mem::discriminant(&self.peek().token_type) == std::mem::discriminant(token_type)
        }
    }

    /// Consume a token if it matches the given type
    fn match_token(&mut self, token_type: &TokenType) -> bool {
        if self.check(token_type) {
            self.advance();
            true
        } else {
            false
        }
    }

    /// Consume a token, expecting it to be of the given type
    fn consume(&mut self, token_type: TokenType, message: &str) -> ParseResult<&Token> {
        if self.check(&token_type) {
            Ok(self.advance())
        } else {
            let pos = self.peek().position;
            Err(AhkError::parse_error(pos.line, pos.column, message))
        }
    }

    /// Parse a statement
    fn parse_statement(&mut self) -> ParseResult<Statement> {
        // Skip comments
        if matches!(self.peek().token_type, TokenType::Comment(_)) {
            self.advance();
            return self.parse_statement(); // Recursively parse the next statement
        }

        match &self.peek().token_type {
            TokenType::Hotkey(_) => self.parse_hotkey(),
            TokenType::Hotstring(_) => self.parse_hotstring(),
            TokenType::If => self.parse_if(),
            TokenType::Loop => self.parse_loop(),
            TokenType::While => self.parse_while(),
            TokenType::For => self.parse_for(),
            TokenType::Break => self.parse_break(),
            TokenType::Continue => self.parse_continue(),
            TokenType::Return => self.parse_return(),
            TokenType::Exit => self.parse_exit(),
            TokenType::Goto => self.parse_goto(),
            TokenType::LeftBrace => self.parse_block(),
            TokenType::Identifier(_name) => {
                // Check if this is a label (identifier followed by colon)
                if self.tokens.get(self.current + 1)
                    .map(|t| matches!(t.token_type, TokenType::Colon))
                    .unwrap_or(false)
                {
                    self.parse_label()
                } else {
                    // Parse as expression statement
                    let expr = self.parse_expression()?;
                    self.consume_newline_or_eof()?;
                    Ok(Statement::Expression(expr))
                }
            }
            _ => {
                // Parse as expression statement
                let expr = self.parse_expression()?;
                self.consume_newline_or_eof()?;
                Ok(Statement::Expression(expr))
            }
        }
    }

    /// Parse a hotkey definition
    fn parse_hotkey(&mut self) -> ParseResult<Statement> {
        let token = self.advance();
        let position = token.position;

        if let TokenType::Hotkey(trigger) = &token.token_type {
            let trigger = trigger.clone(); // Clone early to avoid borrow issues
            let mut body = Vec::new();

            // Parse the body until we hit a return statement or end of block
            while !self.is_at_end() && !self.check(&TokenType::Return) {
                if self.match_token(&TokenType::Newline) {
                    continue;
                }

                // Check for return statement
                if self.check(&TokenType::Return) {
                    break;
                }

                body.push(self.parse_statement()?);
            }

            // Consume optional return statement
            if self.match_token(&TokenType::Return) {
                self.consume_newline_or_eof()?;
            }

            Ok(Statement::Hotkey {
                trigger,
                body,
                position,
            })
        } else {
            unreachable!("Expected hotkey token")
        }
    }

    /// Parse a hotstring definition
    fn parse_hotstring(&mut self) -> ParseResult<Statement> {
        let token = self.advance();
        let position = token.position;

        if let TokenType::Hotstring(trigger) = &token.token_type {
            let trigger = trigger.clone(); // Clone early to avoid borrow issues
            // The replacement text is everything until the end of the line
            let mut replacement = String::new();

            while !self.is_at_end() && !self.check(&TokenType::Newline) && !self.check(&TokenType::Eof) {
                let token_str = match &self.peek().token_type {
                    TokenType::String(s) => s.clone(),
                    TokenType::Identifier(id) => id.clone(),
                    _ => self.peek().token_type.to_string(),
                };
                replacement.push_str(&token_str);
                self.advance();

                // Add space between tokens
                if !self.is_at_end() && !self.check(&TokenType::Newline) && !self.check(&TokenType::Eof) {
                    replacement.push(' ');
                }
            }

            self.consume_newline_or_eof()?;

            Ok(Statement::Hotstring {
                trigger,
                replacement: replacement.trim().to_string(),
                position,
            })
        } else {
            unreachable!("Expected hotstring token")
        }
    }

    /// Parse a label definition
    fn parse_label(&mut self) -> ParseResult<Statement> {
        let name_token = self.advance();
        let position = name_token.position;

        if let TokenType::Identifier(name) = &name_token.token_type {
            let name = name.clone(); // Clone early to avoid borrow issues
            self.consume(TokenType::Colon, "Expected ':' after label name")?;
            self.consume_newline_or_eof()?;

            Ok(Statement::Label {
                name,
                position,
            })
        } else {
            unreachable!("Expected identifier for label")
        }
    }

    /// Parse an if statement
    fn parse_if(&mut self) -> ParseResult<Statement> {
        let if_token = self.advance();
        let position = if_token.position;
        
        let condition = self.parse_expression()?;

        // Only consume newline if we're not about to parse a brace block
        if !self.check(&TokenType::LeftBrace) {
            self.consume_newline_or_eof()?;
        }
        
        let then_body = self.parse_block_body()?;
        
        // Parse optional else clause
        let else_body = if self.match_token(&TokenType::Else) {
            // Check for "else if" pattern
            if self.check(&TokenType::If) {
                // Parse "else if" as a nested if statement
                let nested_if = self.parse_if()?;
                Some(vec![nested_if])
            } else {
                // Regular else clause
                // Only consume newline if we're not about to parse a brace block
                if !self.check(&TokenType::LeftBrace) {
                    self.consume_newline_or_eof()?;
                }
                Some(self.parse_block_body()?)
            }
        } else {
            None
        };
        
        Ok(Statement::If {
            condition,
            then_body,
            else_body,
            position,
        })
    }

    /// Parse a loop statement
    fn parse_loop(&mut self) -> ParseResult<Statement> {
        let loop_token = self.advance();
        let position = loop_token.position;

        // Optional comma (for AHK compatibility: "Loop, 5")
        if self.match_token(&TokenType::Comma) {
            // Skip the comma
        }

        // Optional count expression
        let count = if self.check(&TokenType::Newline) || self.check(&TokenType::LeftBrace) {
            None
        } else {
            Some(self.parse_expression()?)
        };

        // Only consume newline if we're not about to parse a brace block
        if !self.check(&TokenType::LeftBrace) {
            self.consume_newline_or_eof()?;
        }

        let body = self.parse_block_body()?;

        Ok(Statement::Loop {
            count,
            body,
            position,
        })
    }

    /// Parse a while statement
    fn parse_while(&mut self) -> ParseResult<Statement> {
        let while_token = self.advance();
        let position = while_token.position;

        let condition = self.parse_expression()?;

        // Only consume newline if we're not about to parse a brace block
        if !self.check(&TokenType::LeftBrace) {
            self.consume_newline_or_eof()?;
        }

        let body = self.parse_block_body()?;

        Ok(Statement::While {
            condition,
            body,
            position,
        })
    }

    /// Parse a for statement
    fn parse_for(&mut self) -> ParseResult<Statement> {
        let for_token = self.advance();
        let position = for_token.position;

        let variable = if let TokenType::Identifier(name) = &self.advance().token_type {
            name.clone()
        } else {
            return Err(AhkError::parse_error(
                position.line,
                position.column,
                "Expected variable name in for loop",
            ));
        };

        // Expect 'in' keyword (we'll treat it as an identifier for now)
        if let TokenType::Identifier(keyword) = &self.peek().token_type {
            if keyword.to_lowercase() == "in" {
                self.advance();
            }
        }

        let iterable = self.parse_expression()?;

        // Only consume newline if we're not about to parse a brace block
        if !self.check(&TokenType::LeftBrace) {
            self.consume_newline_or_eof()?;
        }

        let body = self.parse_block_body()?;

        Ok(Statement::For {
            variable,
            iterable,
            body,
            position,
        })
    }

    /// Parse a break statement
    fn parse_break(&mut self) -> ParseResult<Statement> {
        let break_token = self.advance();
        let position = break_token.position;
        self.consume_newline_or_eof()?;

        Ok(Statement::Break { position })
    }

    /// Parse a continue statement
    fn parse_continue(&mut self) -> ParseResult<Statement> {
        let continue_token = self.advance();
        let position = continue_token.position;
        self.consume_newline_or_eof()?;

        Ok(Statement::Continue { position })
    }

    /// Parse a return statement
    fn parse_return(&mut self) -> ParseResult<Statement> {
        let return_token = self.advance();
        let position = return_token.position;

        let value = if self.check(&TokenType::Newline) || self.check(&TokenType::Eof) {
            None
        } else {
            Some(self.parse_expression()?)
        };

        self.consume_newline_or_eof()?;

        Ok(Statement::Return { value, position })
    }

    /// Parse an exit statement
    fn parse_exit(&mut self) -> ParseResult<Statement> {
        let exit_token = self.advance();
        let position = exit_token.position;

        let code = if self.check(&TokenType::Newline) || self.check(&TokenType::Eof) {
            None
        } else {
            Some(self.parse_expression()?)
        };

        self.consume_newline_or_eof()?;

        Ok(Statement::Exit { code, position })
    }

    /// Parse a goto statement
    fn parse_goto(&mut self) -> ParseResult<Statement> {
        let goto_token = self.advance();
        let position = goto_token.position;

        let label = if let TokenType::Identifier(name) = &self.advance().token_type {
            name.clone()
        } else {
            return Err(AhkError::parse_error(
                position.line,
                position.column,
                "Expected label name after goto",
            ));
        };

        self.consume_newline_or_eof()?;

        Ok(Statement::Goto { label, position })
    }

    /// Parse a block statement
    fn parse_block(&mut self) -> ParseResult<Statement> {
        let brace_token = self.advance(); // consume '{'
        let position = brace_token.position;

        let mut statements = Vec::new();

        while !self.check(&TokenType::RightBrace) && !self.is_at_end() {
            if self.match_token(&TokenType::Newline) {
                continue;
            }
            statements.push(self.parse_statement()?);
        }

        self.consume(TokenType::RightBrace, "Expected '}' to close block")?;

        Ok(Statement::Block {
            statements,
            position,
        })
    }

    /// Parse block body (statements until end of block context)
    fn parse_block_body(&mut self) -> ParseResult<Vec<Statement>> {
        let mut statements = Vec::new();

        if self.match_token(&TokenType::LeftBrace) {
            // Skip any comments after the opening brace
            while matches!(self.peek().token_type, TokenType::Comment(_)) {
                self.advance();
            }

            // Explicit block with braces
            while !self.check(&TokenType::RightBrace) && !self.is_at_end() {
                if self.match_token(&TokenType::Newline) {
                    continue;
                }
                // Skip comments within the block
                if matches!(self.peek().token_type, TokenType::Comment(_)) {
                    self.advance();
                    continue;
                }
                statements.push(self.parse_statement()?);
            }
            self.consume(TokenType::RightBrace, "Expected '}' to close block")?;
        } else {
            // Implicit block - single statement or until dedent
            if !self.check(&TokenType::Newline) && !self.is_at_end() {
                statements.push(self.parse_statement()?);
            }
        }

        Ok(statements)
    }

    /// Parse an expression
    fn parse_expression(&mut self) -> ParseResult<Expression> {
        self.parse_assignment()
    }

    /// Parse assignment expression
    fn parse_assignment(&mut self) -> ParseResult<Expression> {
        let expr = self.parse_or()?;

        if self.match_token(&TokenType::Assign) {
            let position = self.previous().position;
            let value = self.parse_assignment()?;

            if let Expression::Variable { name, .. } = expr {
                return Ok(Expression::Assignment {
                    target: name,
                    value: Box::new(value),
                    position,
                });
            } else {
                return Err(AhkError::parse_error(
                    position.line,
                    position.column,
                    "Invalid assignment target",
                ));
            }
        }

        Ok(expr)
    }

    /// Parse logical OR expression
    fn parse_or(&mut self) -> ParseResult<Expression> {
        let mut expr = self.parse_and()?;

        while self.match_token(&TokenType::Or) {
            let position = self.previous().position;
            let right = self.parse_and()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                operator: BinaryOperator::Or,
                right: Box::new(right),
                position,
            };
        }

        Ok(expr)
    }

    /// Parse logical AND expression
    fn parse_and(&mut self) -> ParseResult<Expression> {
        let mut expr = self.parse_equality()?;

        while self.match_token(&TokenType::And) {
            let position = self.previous().position;
            let right = self.parse_equality()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                operator: BinaryOperator::And,
                right: Box::new(right),
                position,
            };
        }

        Ok(expr)
    }

    /// Parse equality expression
    fn parse_equality(&mut self) -> ParseResult<Expression> {
        let mut expr = self.parse_comparison()?;

        while let Some(op) = self.match_equality_operator() {
            let position = self.previous().position;
            let right = self.parse_comparison()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                operator: op,
                right: Box::new(right),
                position,
            };
        }

        Ok(expr)
    }

    /// Match equality operators
    fn match_equality_operator(&mut self) -> Option<BinaryOperator> {
        if self.match_token(&TokenType::Equal) {
            Some(BinaryOperator::Equal)
        } else if self.match_token(&TokenType::NotEqual) {
            Some(BinaryOperator::NotEqual)
        } else {
            None
        }
    }

    /// Parse comparison expression
    fn parse_comparison(&mut self) -> ParseResult<Expression> {
        let mut expr = self.parse_term()?;

        while let Some(op) = self.match_comparison_operator() {
            let position = self.previous().position;
            let right = self.parse_term()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                operator: op,
                right: Box::new(right),
                position,
            };
        }

        Ok(expr)
    }

    /// Match comparison operators
    fn match_comparison_operator(&mut self) -> Option<BinaryOperator> {
        if self.match_token(&TokenType::Greater) {
            Some(BinaryOperator::Greater)
        } else if self.match_token(&TokenType::GreaterEqual) {
            Some(BinaryOperator::GreaterEqual)
        } else if self.match_token(&TokenType::Less) {
            Some(BinaryOperator::Less)
        } else if self.match_token(&TokenType::LessEqual) {
            Some(BinaryOperator::LessEqual)
        } else {
            None
        }
    }

    /// Parse term expression (addition/subtraction)
    fn parse_term(&mut self) -> ParseResult<Expression> {
        let mut expr = self.parse_factor()?;

        while let Some(op) = self.match_term_operator() {
            let position = self.previous().position;
            let right = self.parse_factor()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                operator: op,
                right: Box::new(right),
                position,
            };
        }

        Ok(expr)
    }

    /// Match term operators
    fn match_term_operator(&mut self) -> Option<BinaryOperator> {
        if self.match_token(&TokenType::Minus) {
            Some(BinaryOperator::Subtract)
        } else if self.match_token(&TokenType::Plus) {
            Some(BinaryOperator::Add)
        } else {
            None
        }
    }

    /// Parse factor expression (multiplication/division/modulo)
    fn parse_factor(&mut self) -> ParseResult<Expression> {
        let mut expr = self.parse_unary()?;

        while let Some(op) = self.match_factor_operator() {
            let position = self.previous().position;
            let right = self.parse_unary()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                operator: op,
                right: Box::new(right),
                position,
            };
        }

        Ok(expr)
    }

    /// Match factor operators
    fn match_factor_operator(&mut self) -> Option<BinaryOperator> {
        if self.match_token(&TokenType::Divide) {
            Some(BinaryOperator::Divide)
        } else if self.match_token(&TokenType::Multiply) {
            Some(BinaryOperator::Multiply)
        } else if self.match_token(&TokenType::Modulo) {
            Some(BinaryOperator::Modulo)
        } else {
            None
        }
    }

    /// Parse unary expression
    fn parse_unary(&mut self) -> ParseResult<Expression> {
        if let Some(op) = self.match_unary_operator() {
            let position = self.previous().position;
            let expr = self.parse_unary()?;
            Ok(Expression::Unary {
                operator: op,
                operand: Box::new(expr),
                position,
            })
        } else {
            self.parse_call()
        }
    }

    /// Match unary operators
    fn match_unary_operator(&mut self) -> Option<UnaryOperator> {
        if self.match_token(&TokenType::Not) {
            Some(UnaryOperator::Not)
        } else if self.match_token(&TokenType::Minus) {
            Some(UnaryOperator::Minus)
        } else if self.match_token(&TokenType::Plus) {
            Some(UnaryOperator::Plus)
        } else {
            None
        }
    }

    /// Parse function call or member access
    fn parse_call(&mut self) -> ParseResult<Expression> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.match_token(&TokenType::LeftParen) {
                // Function call
                let position = self.previous().position;
                let mut arguments = Vec::new();

                if !self.check(&TokenType::RightParen) {
                    loop {
                        arguments.push(self.parse_expression()?);
                        if !self.match_token(&TokenType::Comma) {
                            break;
                        }
                    }
                }

                self.consume(TokenType::RightParen, "Expected ')' after arguments")?;

                if let Expression::Variable { name, .. } = expr {
                    expr = Expression::Call {
                        name,
                        arguments,
                        position,
                    };
                } else {
                    return Err(AhkError::parse_error(
                        position.line,
                        position.column,
                        "Invalid function call target",
                    ));
                }
            } else if self.match_token(&TokenType::LeftBracket) {
                // Array/object access
                let position = self.previous().position;
                let index = self.parse_expression()?;
                self.consume(TokenType::RightBracket, "Expected ']' after index")?;

                expr = Expression::Index {
                    object: Box::new(expr),
                    index: Box::new(index),
                    position,
                };
            } else if self.match_token(&TokenType::Dot) {
                // Member access
                let position = self.previous().position;

                if let TokenType::Identifier(member) = &self.advance().token_type {
                    expr = Expression::Member {
                        object: Box::new(expr),
                        member: member.clone(),
                        position,
                    };
                } else {
                    return Err(AhkError::parse_error(
                        position.line,
                        position.column,
                        "Expected member name after '.'",
                    ));
                }
            } else {
                break;
            }
        }

        Ok(expr)
    }

    /// Parse primary expression
    fn parse_primary(&mut self) -> ParseResult<Expression> {
        let token = self.advance();
        let position = token.position;

        match &token.token_type {
            TokenType::String(value) => Ok(Expression::String {
                value: value.clone(),
                position,
            }),
            TokenType::Integer(value) => Ok(Expression::Integer {
                value: *value,
                position,
            }),
            TokenType::Float(value) => Ok(Expression::Float {
                value: *value,
                position,
            }),
            TokenType::Boolean(value) => Ok(Expression::Boolean {
                value: *value,
                position,
            }),
            TokenType::Identifier(name) => Ok(Expression::Variable {
                name: name.clone(),
                position,
            }),
            TokenType::LeftParen => {
                let expr = self.parse_expression()?;
                self.consume(TokenType::RightParen, "Expected ')' after expression")?;
                Ok(expr)
            }
            _ => Err(AhkError::parse_error(
                position.line,
                position.column,
                format!("Unexpected token: {}", token.token_type),
            )),
        }
    }

    /// Consume a newline or EOF, skipping any comments
    fn consume_newline_or_eof(&mut self) -> ParseResult<()> {
        // Skip any comments first
        while matches!(self.peek().token_type, TokenType::Comment(_)) {
            self.advance();
        }

        if self.is_at_end() || self.match_token(&TokenType::Newline) || self.match_token(&TokenType::Eof) {
            Ok(())
        } else {
            let pos = self.peek().position;
            Err(AhkError::parse_error(
                pos.line,
                pos.column,
                "Expected newline or end of file",
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_hotkey() {
        let mut parser = Parser::new("^j::\nSend(\"Hello\")\nreturn").unwrap();
        let script = parser.parse().unwrap();

        assert_eq!(script.statements.len(), 1);
        if let Statement::Hotkey { trigger, body, .. } = &script.statements[0] {
            assert_eq!(trigger, "^j");
            assert_eq!(body.len(), 1);
        } else {
            panic!("Expected hotkey statement");
        }
    }

    #[test]
    fn test_parse_hotstring() {
        let mut parser = Parser::new("::btw::by the way").unwrap();
        let script = parser.parse().unwrap();

        assert_eq!(script.statements.len(), 1);
        if let Statement::Hotstring { trigger, replacement, .. } = &script.statements[0] {
            assert_eq!(trigger, "btw");
            assert_eq!(replacement, "by the way");
        } else {
            panic!("Expected hotstring statement");
        }
    }

    #[test]
    fn test_parse_if_statement() {
        let mut parser = Parser::new("if x = 1\nSend(\"Hello\")").unwrap();
        let script = parser.parse().unwrap();

        assert_eq!(script.statements.len(), 1);
        if let Statement::If { condition, then_body, .. } = &script.statements[0] {
            assert!(matches!(condition, Expression::Binary { .. }));
            assert_eq!(then_body.len(), 1);
        } else {
            panic!("Expected if statement");
        }
    }

    #[test]
    fn test_parse_expression() {
        let mut parser = Parser::new("x := 1 + 2 * 3").unwrap();
        let script = parser.parse().unwrap();

        assert_eq!(script.statements.len(), 1);
        if let Statement::Expression(Expression::Assignment { target, value, .. }) = &script.statements[0] {
            assert_eq!(target, "x");
            assert!(matches!(**value, Expression::Binary { .. }));
        } else {
            panic!("Expected assignment expression");
        }
    }
}
