use super::ast::{BinaryOp, Expr, ExprKind, UnaryOp};
use super::lexer::{Span, Token, TokenKind, tokenize};
use crate::collection::ValueType;
use crate::error::QueryError;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

pub(crate) fn parse(input: &str) -> Result<Expr, QueryError> {
    let tokens = tokenize(input)?;
    let mut parser = Parser { tokens, pos: 0 };
    let expr = parser.parse_or()?;
    if !matches!(parser.peek().kind, TokenKind::Eof) {
        return Err(parser.err_at(parser.peek().span.start, "unexpected trailing token"));
    }
    Ok(expr)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn advance(&mut self) -> Token {
        let tok = self.tokens[self.pos].clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn err_at(&self, position: usize, message: impl Into<String>) -> QueryError {
        QueryError::InvalidExpression {
            position,
            message: message.into(),
        }
    }

    fn expect(
        &mut self,
        check: impl FnOnce(&TokenKind) -> bool,
        expected: &str,
    ) -> Result<Token, QueryError> {
        let tok = self.peek();
        if check(&tok.kind) {
            Ok(self.advance())
        } else {
            Err(self.err_at(tok.span.start, format!("expected {expected}")))
        }
    }

    fn expect_kw(&mut self, kw: &str) -> Result<Token, QueryError> {
        let tok = self.peek();
        if tok.is_keyword(kw) {
            Ok(self.advance())
        } else {
            Err(self.err_at(tok.span.start, format!("expected `{kw}`")))
        }
    }

    fn parse_or(&mut self) -> Result<Expr, QueryError> {
        let mut lhs = self.parse_xor()?;
        while self.peek().is_keyword("OR") || matches!(self.peek().kind, TokenKind::OrOr) {
            self.advance();
            let rhs = self.parse_xor()?;
            let span = Span {
                start: lhs.span.start,
                end: rhs.span.end,
            };
            lhs = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Or,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }

    fn parse_xor(&mut self) -> Result<Expr, QueryError> {
        let mut lhs = self.parse_and()?;
        while self.peek().is_keyword("XOR") {
            self.advance();
            let rhs = self.parse_and()?;
            let span = Span {
                start: lhs.span.start,
                end: rhs.span.end,
            };
            lhs = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Xor,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<Expr, QueryError> {
        let mut lhs = self.parse_not()?;
        while self.peek().is_keyword("AND") || matches!(self.peek().kind, TokenKind::AndAnd) {
            self.advance();
            let rhs = self.parse_not()?;
            let span = Span {
                start: lhs.span.start,
                end: rhs.span.end,
            };
            lhs = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::And,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }

    fn parse_not(&mut self) -> Result<Expr, QueryError> {
        if self.peek().is_keyword("NOT") {
            let tok = self.advance();
            let expr = self.parse_not()?;
            let span = Span {
                start: tok.span.start,
                end: expr.span.end,
            };
            return Ok(Expr {
                kind: ExprKind::Unary {
                    op: UnaryOp::Not,
                    expr: Box::new(expr),
                },
                span,
            });
        }
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<Expr, QueryError> {
        let mut lhs = self.parse_add()?;
        loop {
            let op = match &self.peek().kind {
                TokenKind::Eq => Some(BinaryOp::Eq),
                TokenKind::Ne => Some(BinaryOp::Ne),
                TokenKind::Lt => Some(BinaryOp::Lt),
                TokenKind::Le => Some(BinaryOp::Le),
                TokenKind::Gt => Some(BinaryOp::Gt),
                TokenKind::Ge => Some(BinaryOp::Ge),
                _ => None,
            };
            if let Some(op) = op {
                self.advance();
                let rhs = self.parse_add()?;
                let span = Span {
                    start: lhs.span.start,
                    end: rhs.span.end,
                };
                lhs = Expr {
                    kind: ExprKind::Binary {
                        op,
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    },
                    span,
                };
                continue;
            }

            let saved = self.pos;
            let negated = if self.peek().is_keyword("NOT") {
                self.advance();
                true
            } else {
                false
            };

            if self.peek().is_keyword("BETWEEN") {
                self.advance();
                let low = self.parse_add()?;
                self.expect_kw("AND")?;
                let high = self.parse_add()?;
                let span = Span {
                    start: lhs.span.start,
                    end: high.span.end,
                };
                lhs = Expr {
                    kind: ExprKind::Between {
                        expr: Box::new(lhs),
                        low: Box::new(low),
                        high: Box::new(high),
                        negated,
                    },
                    span,
                };
                continue;
            }

            if self.peek().is_keyword("IN") {
                self.advance();
                self.expect(|k| matches!(k, TokenKind::LParen), "`(`")?;
                let mut list = Vec::new();
                if matches!(self.peek().kind, TokenKind::RParen) {
                    return Err(self.err_at(
                        self.peek().span.start,
                        "`IN` list must contain at least one element",
                    ));
                }
                loop {
                    list.push(self.parse_or()?);
                    if matches!(self.peek().kind, TokenKind::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
                let end_tok = self.expect(|k| matches!(k, TokenKind::RParen), "`)`")?;
                let span = Span {
                    start: lhs.span.start,
                    end: end_tok.span.end,
                };
                lhs = Expr {
                    kind: ExprKind::In {
                        expr: Box::new(lhs),
                        list,
                        negated,
                    },
                    span,
                };
                continue;
            }

            if self.peek().is_keyword("LIKE") {
                self.advance();
                let pattern = self.parse_add()?;
                let span = Span {
                    start: lhs.span.start,
                    end: pattern.span.end,
                };
                lhs = Expr {
                    kind: ExprKind::Like {
                        expr: Box::new(lhs),
                        pattern: Box::new(pattern),
                        negated,
                    },
                    span,
                };
                continue;
            }

            self.pos = saved;
            break;
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<Expr, QueryError> {
        let mut lhs = self.parse_mul()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Sub,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_mul()?;
            let span = Span {
                start: lhs.span.start,
                end: rhs.span.end,
            };
            lhs = Expr {
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<Expr, QueryError> {
        let mut lhs = self.parse_unary()?;
        loop {
            let op = if matches!(self.peek().kind, TokenKind::Star) {
                BinaryOp::Mul
            } else if matches!(self.peek().kind, TokenKind::Slash) || self.peek().is_keyword("DIV")
            {
                BinaryOp::Div
            } else if matches!(self.peek().kind, TokenKind::Percent)
                || self.peek().is_keyword("MOD")
            {
                BinaryOp::Mod
            } else {
                break;
            };
            self.advance();
            let rhs = self.parse_unary()?;
            let span = Span {
                start: lhs.span.start,
                end: rhs.span.end,
            };
            lhs = Expr {
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, QueryError> {
        match self.peek().kind {
            TokenKind::Plus => {
                self.advance();
                self.parse_unary()
            }
            TokenKind::Minus => {
                let tok = self.advance();
                if let TokenKind::Int(u) = self.peek().kind {
                    let int_tok = self.advance();
                    let val = if u == (i128::MAX as u128) + 1 {
                        i128::MIN
                    } else {
                        let signed = i128::try_from(u).map_err(|_| {
                            self.err_at(int_tok.span.start, "integer literal is out of range")
                        })?;
                        -signed
                    };
                    return Ok(Expr {
                        kind: ExprKind::Int(val),
                        span: Span {
                            start: tok.span.start,
                            end: int_tok.span.end,
                        },
                    });
                }
                let expr = self.parse_unary()?;
                let span = Span {
                    start: tok.span.start,
                    end: expr.span.end,
                };
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::Neg,
                        expr: Box::new(expr),
                    },
                    span,
                })
            }
            TokenKind::Bang => {
                let tok = self.advance();
                let expr = self.parse_unary()?;
                let span = Span {
                    start: tok.span.start,
                    end: expr.span.end,
                };
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::Not,
                        expr: Box::new(expr),
                    },
                    span,
                })
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, QueryError> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Int(u) => {
                let val = i128::try_from(u)
                    .map_err(|_| self.err_at(tok.span.start, "integer literal is out of range"))?;
                Ok(Expr {
                    kind: ExprKind::Int(val),
                    span: tok.span,
                })
            }
            TokenKind::Str(s) => Ok(Expr {
                kind: ExprKind::Str(s),
                span: tok.span,
            }),
            TokenKind::LParen => {
                let inner = self.parse_or()?;
                let end_tok = self.expect(|k| matches!(k, TokenKind::RParen), "`)`")?;
                Ok(Expr {
                    kind: inner.kind,
                    span: Span {
                        start: tok.span.start,
                        end: end_tok.span.end,
                    },
                })
            }
            TokenKind::Ident(name) => {
                if name.eq_ignore_ascii_case("CASE") {
                    return self.parse_case(tok.span.start);
                }
                if name.eq_ignore_ascii_case("CAST")
                    && matches!(self.peek().kind, TokenKind::LParen)
                {
                    return self.parse_cast(tok.span.start);
                }
                if matches!(self.peek().kind, TokenKind::LParen) {
                    return self.parse_call(name, tok.span.start);
                }
                if name.eq_ignore_ascii_case("TRUE") {
                    return Ok(Expr {
                        kind: ExprKind::Bool(true),
                        span: tok.span,
                    });
                }
                if name.eq_ignore_ascii_case("FALSE") {
                    return Ok(Expr {
                        kind: ExprKind::Bool(false),
                        span: tok.span,
                    });
                }
                if name.eq_ignore_ascii_case("value") {
                    return Ok(Expr {
                        kind: ExprKind::Value,
                        span: tok.span,
                    });
                }
                Err(self.err_at(tok.span.start, format!("unknown identifier `{name}`")))
            }
            _ => Err(self.err_at(tok.span.start, "expected expression")),
        }
    }

    fn parse_case(&mut self, start: usize) -> Result<Expr, QueryError> {
        let operand = if !self.peek().is_keyword("WHEN") {
            Some(Box::new(self.parse_or()?))
        } else {
            None
        };
        let mut whens = Vec::new();
        while self.peek().is_keyword("WHEN") {
            self.advance();
            let cond = self.parse_or()?;
            self.expect_kw("THEN")?;
            let result = self.parse_or()?;
            whens.push((cond, result));
        }
        if whens.is_empty() {
            return Err(self.err_at(self.peek().span.start, "expected `WHEN` in `CASE`"));
        }
        let else_expr = if self.peek().is_keyword("ELSE") {
            self.advance();
            Some(Box::new(self.parse_or()?))
        } else {
            None
        };
        let end_tok = self.expect_kw("END")?;
        Ok(Expr {
            kind: ExprKind::Case {
                operand,
                whens,
                else_expr,
            },
            span: Span {
                start,
                end: end_tok.span.end,
            },
        })
    }

    fn parse_cast(&mut self, start: usize) -> Result<Expr, QueryError> {
        self.expect(|k| matches!(k, TokenKind::LParen), "`(`")?;
        let expr = self.parse_or()?;
        self.expect_kw("AS")?;
        let type_tok = self.advance();
        let TokenKind::Ident(type_name) = type_tok.kind else {
            return Err(self.err_at(type_tok.span.start, "expected type name"));
        };
        let target = parse_value_type(&type_name).ok_or_else(|| {
            self.err_at(
                type_tok.span.start,
                format!("unknown target type `{type_name}`"),
            )
        })?;
        let end_tok = self.expect(|k| matches!(k, TokenKind::RParen), "`)`")?;
        Ok(Expr {
            kind: ExprKind::Cast {
                expr: Box::new(expr),
                target,
            },
            span: Span {
                start,
                end: end_tok.span.end,
            },
        })
    }

    fn parse_call(&mut self, name: String, start: usize) -> Result<Expr, QueryError> {
        self.expect(|k| matches!(k, TokenKind::LParen), "`(`")?;
        let mut args = Vec::new();
        if !matches!(self.peek().kind, TokenKind::RParen) {
            loop {
                args.push(self.parse_or()?);
                if matches!(self.peek().kind, TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        let end_tok = self.expect(|k| matches!(k, TokenKind::RParen), "`)`")?;
        Ok(Expr {
            kind: ExprKind::Call { name, args },
            span: Span {
                start,
                end: end_tok.span.end,
            },
        })
    }
}

pub(crate) fn parse_value_type(name: &str) -> Option<ValueType> {
    if name.eq_ignore_ascii_case("boolean") || name.eq_ignore_ascii_case("bool") {
        Some(ValueType::Boolean)
    } else if name.eq_ignore_ascii_case("uint8") {
        Some(ValueType::Uint8)
    } else if name.eq_ignore_ascii_case("uint16") {
        Some(ValueType::Uint16)
    } else if name.eq_ignore_ascii_case("uint32") {
        Some(ValueType::Uint32)
    } else if name.eq_ignore_ascii_case("uint64") {
        Some(ValueType::Uint64)
    } else if name.eq_ignore_ascii_case("int8") {
        Some(ValueType::Int8)
    } else if name.eq_ignore_ascii_case("int16") {
        Some(ValueType::Int16)
    } else if name.eq_ignore_ascii_case("int32") {
        Some(ValueType::Int32)
    } else if name.eq_ignore_ascii_case("int64") {
        Some(ValueType::Int64)
    } else if name.eq_ignore_ascii_case("string") {
        Some(ValueType::String)
    } else {
        None
    }
}
