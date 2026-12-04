use crate::diagnostics::{Span, Error as SylvaError};
use crate::frontend::ast::{BinaryOp, Expr, ExprKind, UnaryOp, Program, Stmt, StmtKind};
use crate::frontend::token::{Token, TokenKind};

pub struct Parser<'a> {
    tokens: Vec<Token<'a>>,
    pos: usize,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: Vec<Token<'a>>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token<'a> {
        self.tokens
            .get(self.pos)
            .unwrap_or_else(|| self.tokens.last().expect("token stream cannot be empty"))
    }

    fn eat_semicolon(&mut self) -> Option<Span> {
        if self.peek().kind == TokenKind::Semicolon {
            let span = self.peek().span;
            self.advance();
            Some(span)
        } else {
            None
        }
    }

    fn expect_identifier(&mut self) -> Result<(String, Span), SylvaError> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::Identifier(name) => {
                self.advance();
                Ok((name.to_string(), tok.span))
            }
            _ => Err(SylvaError::new(
                format!("Expected identifier, found {:?}", tok.kind),
                tok.span,
            )),
        }
    }

    /// Public entry point to parse a full JavaScript program
    pub fn parse_program(&mut self) -> Result<Program, SylvaError> {
        let mut statements = Vec::new();
        while self.peek().kind != TokenKind::Eof {
            statements.push(self.parse_statement()?);
        }
        Ok(Program { statements })
    }

    fn parse_statement(&mut self) -> Result<Stmt, SylvaError> {
        match self.peek().kind {
            TokenKind::Let | TokenKind::Const | TokenKind::Var => self.parse_var_decl(),
            TokenKind::If => self.parse_if_stmt(),
            TokenKind::While => self.parse_while_stmt(),
            TokenKind::Function => self.parse_function_decl(),
            TokenKind::Return => self.parse_return_stmt(),
            TokenKind::LBrace => self.parse_block_stmt(),
            _ => self.parse_expr_stmt(),
        }
    }

    fn parse_var_decl(&mut self) -> Result<Stmt, SylvaError> {
        let start_span = self.peek().span;
        let is_const = self.peek().kind == TokenKind::Const;
        self.advance(); // consume let / const / var

        let (name, name_span) = self.expect_identifier()?;
        let mut end_span = name_span;

        let init = if self.peek().kind == TokenKind::Assign {
            self.advance(); // consume '='
            let expr = self.parse_expression()?;
            end_span = expr.span;
            Some(expr)
        } else {
            if is_const {
                return Err(SylvaError::new(
                    "Missing initializer in const declaration",
                    start_span.merge(name_span),
                ));
            }
            None
        };

        if let Some(semi_span) = self.eat_semicolon() {
            end_span = semi_span;
        }

        Ok(Stmt {
            kind: StmtKind::VarDecl {
                is_const,
                name,
                init,
            },
            span: start_span.merge(end_span),
        })
    }

    fn parse_block_stmt(&mut self) -> Result<Stmt, SylvaError> {
        let start_span = self.expect(TokenKind::LBrace)?;
        let mut statements = Vec::new();

        while self.peek().kind != TokenKind::RBrace && self.peek().kind != TokenKind::Eof {
            statements.push(self.parse_statement()?);
        }

        let end_span = self.expect(TokenKind::RBrace)?;
        Ok(Stmt {
            kind: StmtKind::Block(statements),
            span: start_span.merge(end_span),
        })
    }

    fn parse_if_stmt(&mut self) -> Result<Stmt, SylvaError> {
        let start_span = self.peek().span;
        self.advance(); // consume 'if'

        self.expect(TokenKind::LParen)?;
        let condition = self.parse_expression()?;
        self.expect(TokenKind::RParen)?;

        let then_branch = self.parse_statement()?;
        let mut end_span = then_branch.span;

        let else_branch = if self.peek().kind == TokenKind::Else {
            self.advance(); // consume 'else'
            let stmt = self.parse_statement()?;
            end_span = stmt.span;
            Some(Box::new(stmt))
        } else {
            None
        };

        Ok(Stmt {
            kind: StmtKind::If {
                condition,
                then_branch: Box::new(then_branch),
                else_branch,
            },
            span: start_span.merge(end_span),
        })
    }

    fn parse_while_stmt(&mut self) -> Result<Stmt, SylvaError> {
        let start_span = self.peek().span;
        self.advance(); // consume 'while'

        self.expect(TokenKind::LParen)?;
        let condition = self.parse_expression()?;
        self.expect(TokenKind::RParen)?;

        let body = self.parse_statement()?;
        let span = start_span.merge(body.span);

        Ok(Stmt {
            kind: StmtKind::While {
                condition,
                body: Box::new(body),
            },
            span,
        })
    }

    fn parse_function_decl(&mut self) -> Result<Stmt, SylvaError> {
        let start_span = self.peek().span;
        self.advance(); // consume 'function'

        let (name, _) = self.expect_identifier()?;
        self.expect(TokenKind::LParen)?;

        let mut params = Vec::new();
        if self.peek().kind != TokenKind::RParen {
            loop {
                let (param, _) = self.expect_identifier()?;
                params.push(param);
                if self.peek().kind == TokenKind::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(TokenKind::RParen)?;

        let block = self.parse_block_stmt()?;
        let end_span = block.span;
        let StmtKind::Block(body) = block.kind else {
            unreachable!()
        };

        Ok(Stmt {
            kind: StmtKind::FunctionDecl { name, params, body },
            span: start_span.merge(end_span),
        })
    }

    fn parse_return_stmt(&mut self) -> Result<Stmt, SylvaError> {
        let start_span = self.peek().span;
        self.advance(); // consume 'return'

        let mut end_span = start_span;
        let value = if self.peek().kind != TokenKind::Semicolon
            && self.peek().kind != TokenKind::RBrace
            && self.peek().kind != TokenKind::Eof
        {
            let expr = self.parse_expression()?;
            end_span = expr.span;
            Some(expr)
        } else {
            None
        };

        if let Some(semi_span) = self.eat_semicolon() {
            end_span = semi_span;
        }

        Ok(Stmt {
            kind: StmtKind::Return(value),
            span: start_span.merge(end_span),
        })
    }

    fn parse_expr_stmt(&mut self) -> Result<Stmt, SylvaError> {
        let expr = self.parse_expression()?;
        let mut span = expr.span;
        if let Some(semi_span) = self.eat_semicolon() {
            span = span.merge(semi_span);
        }
        Ok(Stmt {
            kind: StmtKind::ExprStmt(expr),
            span,
        })
    }
    fn advance(&mut self) -> &Token<'a> {
        let tok = &self.tokens[self.pos];
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }
    fn expect(&mut self, expected: TokenKind<'a>) -> Result<Span, SylvaError> {
        let tok = self.peek();
        if tok.kind == expected {
            let span = tok.span;
            self.advance();
            Ok(span)
        } else {
            Err(SylvaError::new(
                format!("Expected {:?}, found {:?}", expected, tok.kind),
                tok.span,
            ))
        }
    }
    pub fn parse_expression(&mut self) -> Result<Expr, SylvaError> {
        self.parse_expr_bp(0)
    }
    fn parse_expr_bp(&mut self, min_bp: u8) -> Result<Expr, SylvaError> {
        let mut lhs = self.parse_prefix()?;

        loop {
            let next_kind = self.peek().kind.clone();
            if next_kind == TokenKind::LParen {
                let (l_bp, _) = (15, 16);
                if l_bp < min_bp {
                    break;
                }
                lhs = self.parse_call(lhs)?;
                continue;
            }
            if next_kind == TokenKind::Assign {
                let (l_bp, r_bp) = (1, 1);
                if l_bp < min_bp {
                    break;
                }
                self.advance(); // consume '='
                let rhs = self.parse_expr_bp(r_bp)?;
                let span = lhs.span.merge(rhs.span);

                let ExprKind::Identifier(name) = lhs.kind else {
                    return Err(SylvaError::new(
                        "Invalid assignment target (must be an identifier)",
                        lhs.span,
                    ));
                };

                lhs = Expr {
                    kind: ExprKind::Assign {
                        name,
                        value: Box::new(rhs),
                    },
                    span,
                };
                continue;
            }
            let Some((op, l_bp, r_bp)) = infix_binding_power(&next_kind) else {
                break;
            };

            if l_bp < min_bp {
                break;
            }

            self.advance(); // consume operator
            let rhs = self.parse_expr_bp(r_bp)?;
            let span = lhs.span.merge(rhs.span);

            lhs = Expr {
                kind: ExprKind::Binary {
                    left: Box::new(lhs),
                    op,
                    right: Box::new(rhs),
                },
                span,
            };
        }

        Ok(lhs)
    }

    fn parse_prefix(&mut self) -> Result<Expr, SylvaError> {
        let tok = self.peek().clone();

        match tok.kind {
            TokenKind::Number(n) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Number(n),
                    span: tok.span,
                })
            }
            TokenKind::String(s) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::String(s.to_string()),
                    span: tok.span,
                })
            }
            TokenKind::True => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Bool(true),
                    span: tok.span,
                })
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Bool(false),
                    span: tok.span,
                })
            }
            TokenKind::Null => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Null,
                    span: tok.span,
                })
            }
            TokenKind::Identifier(name) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Identifier(name.to_string()),
                    span: tok.span,
                })
            }
            TokenKind::Minus | TokenKind::Bang => {
                self.advance();
                let op = if tok.kind == TokenKind::Minus {
                    UnaryOp::Negate
                } else {
                    UnaryOp::Not
                };
                let operand = self.parse_expr_bp(13)?; // Unary binds tighter than * and /
                let span = tok.span.merge(operand.span);
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op,
                        operand: Box::new(operand),
                    },
                    span,
                })
            }
            TokenKind::LParen => {
                let start_span = tok.span;
                self.advance(); // consume '('
                let mut expr = self.parse_expr_bp(0)?;
                let end_span = self.expect(TokenKind::RParen)?;
                expr.span = start_span.merge(end_span);
                Ok(expr)
            }
            _ => Err(SylvaError::new(
                format!("unexpected token {:?}", tok.kind),
                tok.span,
            )),
        }
    }

    fn parse_call(&mut self, callee: Expr) -> Result<Expr, SylvaError> {
        self.advance(); // consume '('
        let mut args = Vec::new();

        if self.peek().kind != TokenKind::RParen {
            loop {
                args.push(self.parse_expr_bp(0)?);
                if self.peek().kind == TokenKind::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }

        let end_span = self.expect(TokenKind::RParen)?;
        let span = callee.span.merge(end_span);

        Ok(Expr {
            kind: ExprKind::Call {
                callee: Box::new(callee),
                args,
            },
            span,
        })
    }
}

fn infix_binding_power(kind: &TokenKind) -> Option<(BinaryOp, u8, u8)> {
    let info = match kind {
        TokenKind::Or => (BinaryOp::Or, 3, 4),
        TokenKind::And => (BinaryOp::And, 5, 6),
        TokenKind::Eq => (BinaryOp::Eq, 7, 8),
        TokenKind::StrictEq => (BinaryOp::StrictEq, 7, 8),
        TokenKind::NotEq => (BinaryOp::NotEq, 7, 8),
        TokenKind::StrictNotEq => (BinaryOp::StrictNotEq, 7, 8),
        TokenKind::Lt => (BinaryOp::Lt, 9, 10),
        TokenKind::LtEq => (BinaryOp::LtEq, 9, 10),
        TokenKind::Gt => (BinaryOp::Gt, 9, 10),
        TokenKind::GtEq => (BinaryOp::GtEq, 9, 10),
        TokenKind::Plus => (BinaryOp::Add, 11, 12),
        TokenKind::Minus => (BinaryOp::Sub, 11, 12),
        TokenKind::Star => (BinaryOp::Mul, 13, 14),
        TokenKind::Slash => (BinaryOp::Div, 13, 14),
        TokenKind::Percent => (BinaryOp::Mod, 13, 14),
        _ => return None,
    };
    Some(info)
}
