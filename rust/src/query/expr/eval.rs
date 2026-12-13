use super::ast::{BinaryOp, UnaryOp};
use super::value::ExprValue;
use crate::collection::ValueType;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

#[derive(Debug, Clone)]
pub(crate) enum TypedExpr {
    Value,
    Const(ExprValue),
    Unary {
        op: UnaryOp,
        expr: Box<TypedExpr>,
    },
    Binary {
        op: BinaryOp,
        lhs: Box<TypedExpr>,
        rhs: Box<TypedExpr>,
    },
    Between {
        expr: Box<TypedExpr>,
        low: Box<TypedExpr>,
        high: Box<TypedExpr>,
        negated: bool,
    },
    In {
        expr: Box<TypedExpr>,
        list: Vec<TypedExpr>,
        negated: bool,
    },
    Like {
        expr: Box<TypedExpr>,
        pattern: Box<TypedExpr>,
        negated: bool,
    },
    Case {
        operand: Option<Box<TypedExpr>>,
        whens: Vec<(TypedExpr, TypedExpr)>,
        else_expr: Box<TypedExpr>,
    },
    Cast {
        expr: Box<TypedExpr>,
        source_ty: ValueType,
        target_ty: ValueType,
    },
    Call {
        func: BuiltinFunc,
        args: Vec<TypedExpr>,
        arg_types: Vec<ValueType>,
    },
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum BuiltinFunc {
    If,
    Abs,
    Least,
    Greatest,
    CharLength,
    Concat,
    Lower,
    Upper,
}

impl TypedExpr {
    pub(crate) fn eval(&self, input: &ExprValue) -> ExprValue {
        match self {
            Self::Value => input.clone(),
            Self::Const(v) => v.clone(),
            Self::Unary { op, expr } => {
                let v = expr.eval(input);
                match op {
                    UnaryOp::Neg => v.saturating_neg(),
                    UnaryOp::Not => ExprValue::Bool(!v.as_bool()),
                }
            }
            Self::Binary { op, lhs, rhs } => match op {
                BinaryOp::And => {
                    if !lhs.eval(input).as_bool() {
                        ExprValue::Bool(false)
                    } else {
                        ExprValue::Bool(rhs.eval(input).as_bool())
                    }
                }
                BinaryOp::Or => {
                    if lhs.eval(input).as_bool() {
                        ExprValue::Bool(true)
                    } else {
                        ExprValue::Bool(rhs.eval(input).as_bool())
                    }
                }
                BinaryOp::Xor => {
                    ExprValue::Bool(lhs.eval(input).as_bool() ^ rhs.eval(input).as_bool())
                }
                BinaryOp::Add => lhs.eval(input).saturating_add(&rhs.eval(input)),
                BinaryOp::Sub => lhs.eval(input).saturating_sub(&rhs.eval(input)),
                BinaryOp::Mul => lhs.eval(input).saturating_mul(&rhs.eval(input)),
                BinaryOp::Div => lhs.eval(input).saturating_div(&rhs.eval(input)),
                BinaryOp::Mod => lhs.eval(input).safe_rem(&rhs.eval(input)),
                BinaryOp::Eq => ExprValue::Bool(
                    lhs.eval(input).cmp_same_type(&rhs.eval(input)) == Ordering::Equal,
                ),
                BinaryOp::Ne => ExprValue::Bool(
                    lhs.eval(input).cmp_same_type(&rhs.eval(input)) != Ordering::Equal,
                ),
                BinaryOp::Lt => ExprValue::Bool(
                    lhs.eval(input).cmp_same_type(&rhs.eval(input)) == Ordering::Less,
                ),
                BinaryOp::Le => ExprValue::Bool(
                    lhs.eval(input).cmp_same_type(&rhs.eval(input)) != Ordering::Greater,
                ),
                BinaryOp::Gt => ExprValue::Bool(
                    lhs.eval(input).cmp_same_type(&rhs.eval(input)) == Ordering::Greater,
                ),
                BinaryOp::Ge => ExprValue::Bool(
                    lhs.eval(input).cmp_same_type(&rhs.eval(input)) != Ordering::Less,
                ),
            },
            Self::Between {
                expr,
                low,
                high,
                negated,
            } => {
                let v = expr.eval(input);
                let l = low.eval(input);
                let h = high.eval(input);
                let inside = v.cmp_same_type(&l) != Ordering::Less
                    && v.cmp_same_type(&h) != Ordering::Greater;
                ExprValue::Bool(inside ^ *negated)
            }
            Self::In {
                expr,
                list,
                negated,
            } => {
                let v = expr.eval(input);
                let found = list
                    .iter()
                    .any(|item| v.cmp_same_type(&item.eval(input)) == Ordering::Equal);
                ExprValue::Bool(found ^ *negated)
            }
            Self::Like {
                expr,
                pattern,
                negated,
            } => {
                let s = match expr.eval(input) {
                    ExprValue::String(s) => s,
                    _ => unreachable!("LIKE の左辺は文字列"),
                };
                let p = match pattern.eval(input) {
                    ExprValue::String(p) => p,
                    _ => unreachable!("LIKE の右辺は文字列"),
                };
                let matched = like_match(&s, &p);
                ExprValue::Bool(matched ^ *negated)
            }
            Self::Case {
                operand,
                whens,
                else_expr,
            } => {
                if let Some(op) = operand {
                    let target = op.eval(input);
                    for (cond, res) in whens {
                        if target.cmp_same_type(&cond.eval(input)) == Ordering::Equal {
                            return res.eval(input);
                        }
                    }
                } else {
                    for (cond, res) in whens {
                        if cond.eval(input).as_bool() {
                            return res.eval(input);
                        }
                    }
                }
                else_expr.eval(input)
            }
            Self::Cast {
                expr,
                source_ty,
                target_ty,
            } => expr.eval(input).cast_to(target_ty, source_ty),
            Self::Call {
                func,
                args,
                arg_types,
            } => match func {
                BuiltinFunc::If => {
                    if args[0].eval(input).as_bool() {
                        args[1].eval(input)
                    } else {
                        args[2].eval(input)
                    }
                }
                BuiltinFunc::Abs => args[0].eval(input).saturating_abs(),
                BuiltinFunc::Least => {
                    let mut best = args[0].eval(input);
                    for arg in &args[1..] {
                        let cand = arg.eval(input);
                        if cand.cmp_same_type(&best) == Ordering::Less {
                            best = cand;
                        }
                    }
                    best
                }
                BuiltinFunc::Greatest => {
                    let mut best = args[0].eval(input);
                    for arg in &args[1..] {
                        let cand = arg.eval(input);
                        if cand.cmp_same_type(&best) == Ordering::Greater {
                            best = cand;
                        }
                    }
                    best
                }
                BuiltinFunc::CharLength => match args[0].eval(input) {
                    ExprValue::String(s) => ExprValue::U64(s.chars().count() as u64),
                    _ => unreachable!("CHAR_LENGTH の引数は文字列"),
                },
                BuiltinFunc::Concat => {
                    let mut out = String::new();
                    for (arg, ty) in args.iter().zip(arg_types.iter()) {
                        out.push_str(&arg.eval(input).to_display_string(ty));
                    }
                    ExprValue::String(out)
                }
                BuiltinFunc::Lower => match args[0].eval(input) {
                    ExprValue::String(s) => ExprValue::String(s.to_lowercase()),
                    _ => unreachable!("LOWER の引数は文字列"),
                },
                BuiltinFunc::Upper => match args[0].eval(input) {
                    ExprValue::String(s) => ExprValue::String(s.to_uppercase()),
                    _ => unreachable!("UPPER の引数は文字列"),
                },
            },
        }
    }
}

/// `%`（0 文字以上）と `_`（1 文字）および `\` エスケープによる線形 DP パターンマッチ。
fn like_match(text: &str, pattern: &str) -> bool {
    #[derive(Clone, Copy)]
    enum PatToken {
        AnySeq,
        AnyOne,
        Char(char),
    }

    let mut pat = Vec::new();
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        match c {
            '%' => {
                if !matches!(pat.last(), Some(PatToken::AnySeq)) {
                    pat.push(PatToken::AnySeq);
                }
            }
            '_' => pat.push(PatToken::AnyOne),
            '\\' => match chars.next() {
                Some(escaped) => pat.push(PatToken::Char(escaped)),
                None => pat.push(PatToken::Char('\\')),
            },
            other => pat.push(PatToken::Char(other)),
        }
    }

    let text_chars: Vec<char> = text.chars().collect();
    let n = text_chars.len();
    let m = pat.len();
    let mut prev = vec![false; n + 1];
    let mut curr = vec![false; n + 1];
    prev[0] = true;

    for token in pat {
        curr.fill(false);
        match token {
            PatToken::AnySeq => {
                let mut seen = false;
                for j in 0..=n {
                    if prev[j] {
                        seen = true;
                    }
                    curr[j] = seen;
                }
            }
            PatToken::AnyOne => {
                curr[1..=n].copy_from_slice(&prev[..n]);
            }
            PatToken::Char(ch) => {
                for j in 1..=n {
                    if prev[j - 1] && text_chars[j - 1] == ch {
                        curr[j] = true;
                    }
                }
            }
        }
        core::mem::swap(&mut prev, &mut curr);
        let _ = m;
    }

    prev[n]
}
