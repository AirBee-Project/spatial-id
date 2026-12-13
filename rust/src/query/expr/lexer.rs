use crate::error::QueryError;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Span {
    pub(crate) start: usize,
    pub(crate) end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TokenKind {
    Ident(String),
    Int(u128),
    Str(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Bang,
    AndAnd,
    OrOr,
    LParen,
    RParen,
    Comma,
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) span: Span,
}

impl Token {
    pub(crate) fn is_keyword(&self, kw: &str) -> bool {
        matches!(&self.kind, TokenKind::Ident(s) if s.eq_ignore_ascii_case(kw))
    }
}

pub(crate) fn tokenize(input: &str) -> Result<Vec<Token>, QueryError> {
    let bytes = input.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }

        let start = i;
        match b {
            b'+' => {
                i += 1;
                tokens.push(tok(TokenKind::Plus, start, i));
            }
            b'-' => {
                i += 1;
                tokens.push(tok(TokenKind::Minus, start, i));
            }
            b'*' => {
                i += 1;
                tokens.push(tok(TokenKind::Star, start, i));
            }
            b'/' => {
                i += 1;
                tokens.push(tok(TokenKind::Slash, start, i));
            }
            b'%' => {
                i += 1;
                tokens.push(tok(TokenKind::Percent, start, i));
            }
            b'(' => {
                i += 1;
                tokens.push(tok(TokenKind::LParen, start, i));
            }
            b')' => {
                i += 1;
                tokens.push(tok(TokenKind::RParen, start, i));
            }
            b',' => {
                i += 1;
                tokens.push(tok(TokenKind::Comma, start, i));
            }
            b'=' => {
                i += 1;
                tokens.push(tok(TokenKind::Eq, start, i));
            }
            b'!' => {
                if bytes.get(i + 1) == Some(&b'=') {
                    i += 2;
                    tokens.push(tok(TokenKind::Ne, start, i));
                } else {
                    i += 1;
                    tokens.push(tok(TokenKind::Bang, start, i));
                }
            }
            b'<' => match bytes.get(i + 1) {
                Some(b'=') => {
                    i += 2;
                    tokens.push(tok(TokenKind::Le, start, i));
                }
                Some(b'>') => {
                    i += 2;
                    tokens.push(tok(TokenKind::Ne, start, i));
                }
                _ => {
                    i += 1;
                    tokens.push(tok(TokenKind::Lt, start, i));
                }
            },
            b'>' => {
                if bytes.get(i + 1) == Some(&b'=') {
                    i += 2;
                    tokens.push(tok(TokenKind::Ge, start, i));
                } else {
                    i += 1;
                    tokens.push(tok(TokenKind::Gt, start, i));
                }
            }
            b'&' if bytes.get(i + 1) == Some(&b'&') => {
                i += 2;
                tokens.push(tok(TokenKind::AndAnd, start, i));
            }
            b'|' if bytes.get(i + 1) == Some(&b'|') => {
                i += 2;
                tokens.push(tok(TokenKind::OrOr, start, i));
            }
            b'\'' => {
                let (s, next) = lex_string(input, i)?;
                i = next;
                tokens.push(tok(TokenKind::Str(s), start, i));
            }
            b'0'..=b'9' => {
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if i < bytes.len() && (bytes[i].is_ascii_alphabetic() || bytes[i] == b'_') {
                    return Err(QueryError::InvalidExpression {
                        position: i,
                        message: "unexpected character after integer literal".to_string(),
                    });
                }
                let val =
                    input[start..i]
                        .parse::<u128>()
                        .map_err(|_| QueryError::InvalidExpression {
                            position: start,
                            message: "integer literal is too large".to_string(),
                        })?;
                tokens.push(tok(TokenKind::Int(val), start, i));
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                tokens.push(tok(TokenKind::Ident(input[start..i].to_string()), start, i));
            }
            _ => {
                let ch = input[i..].chars().next().unwrap_or('\0');
                return Err(QueryError::InvalidExpression {
                    position: start,
                    message: format!("unexpected character '{ch}'"),
                });
            }
        }
    }

    tokens.push(tok(TokenKind::Eof, bytes.len(), bytes.len()));
    Ok(tokens)
}

fn tok(kind: TokenKind, start: usize, end: usize) -> Token {
    Token {
        kind,
        span: Span { start, end },
    }
}

fn lex_string(input: &str, quote_pos: usize) -> Result<(String, usize), QueryError> {
    let mut out = String::new();
    let mut chars = input[quote_pos + 1..].char_indices();
    while let Some((offset, ch)) = chars.next() {
        match ch {
            '\'' => {
                // `''` はシングルクォート自身のエスケープ
                let next_pos = quote_pos + 1 + offset + 1;
                if input.as_bytes().get(next_pos) == Some(&b'\'') {
                    out.push('\'');
                    chars.next();
                    continue;
                }
                return Ok((out, next_pos));
            }
            '\\' => match chars.next() {
                Some((_, 'n')) => out.push('\n'),
                Some((_, 'r')) => out.push('\r'),
                Some((_, 't')) => out.push('\t'),
                Some((_, '\'')) => out.push('\''),
                Some((_, '\\')) => out.push('\\'),
                Some((_, '%')) => out.push_str("\\%"),
                Some((_, '_')) => out.push_str("\\_"),
                Some((_, other)) => out.push(other),
                None => {
                    return Err(QueryError::InvalidExpression {
                        position: quote_pos,
                        message: "unterminated string literal".to_string(),
                    });
                }
            },
            _ => out.push(ch),
        }
    }
    Err(QueryError::InvalidExpression {
        position: quote_pos,
        message: "unterminated string literal".to_string(),
    })
}
