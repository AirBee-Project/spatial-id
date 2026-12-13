use super::ast::{BinaryOp, Expr, ExprKind, UnaryOp};
use super::eval::{BuiltinFunc, TypedExpr};
use super::lexer::Span;
use super::value::ExprValue;
use crate::collection::ValueType;
use crate::error::QueryError;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

pub(crate) fn compile(
    expr: &Expr,
    input_ty: &ValueType,
    expected: Option<&ValueType>,
) -> Result<(TypedExpr, ValueType), QueryError> {
    if matches!(expected, Some(ValueType::Empty)) {
        return Err(err(
            expr.span,
            "empty output type is not supported in expressions",
        ));
    }
    let compiler = Compiler { input_ty };
    compiler.compile_expr(expr, expected)
}

struct Compiler<'a> {
    input_ty: &'a ValueType,
}

impl<'a> Compiler<'a> {
    fn compile_expr(
        &self,
        expr: &Expr,
        expected: Option<&ValueType>,
    ) -> Result<(TypedExpr, ValueType), QueryError> {
        let (typed, ty) = match &expr.kind {
            ExprKind::Value => {
                if matches!(self.input_ty, ValueType::Empty) {
                    return Err(err(
                        expr.span,
                        "value of type `empty` cannot be used in expressions",
                    ));
                }
                (TypedExpr::Value, self.input_ty.clone())
            }
            ExprKind::Bool(b) => (TypedExpr::Const(ExprValue::Bool(*b)), ValueType::Boolean),
            ExprKind::Int(n) => {
                let target = match expected {
                    Some(ty) if is_integer(ty) => ty.clone(),
                    Some(other) => {
                        return Err(err(
                            expr.span,
                            format!("expected `{other}`, found integer literal `{n}`"),
                        ));
                    }
                    None => ValueType::Int64,
                };
                let val = ExprValue::from_int_literal(*n, &target).ok_or_else(|| {
                    err(
                        expr.span,
                        format!("integer literal `{n}` is out of range for `{target}`"),
                    )
                })?;
                (TypedExpr::Const(val), target)
            }
            ExprKind::Str(s) => match expected {
                Some(ValueType::Enum(variants)) => {
                    let idx = resolve_enum_variant(s, variants, expr.span)?;
                    (
                        TypedExpr::Const(ExprValue::Enum(idx)),
                        ValueType::Enum(variants.clone()),
                    )
                }
                _ => (
                    TypedExpr::Const(ExprValue::String(s.clone())),
                    ValueType::String,
                ),
            },
            ExprKind::Unary { op, expr: inner } => match op {
                UnaryOp::Neg => {
                    let (inner_typed, ty) = self.compile_expr(inner, expected)?;
                    if !is_signed_integer(&ty) {
                        return Err(err(
                            expr.span,
                            format!("unary `-` requires a signed integer type, found `{ty}`"),
                        ));
                    }
                    (
                        TypedExpr::Unary {
                            op: UnaryOp::Neg,
                            expr: Box::new(inner_typed),
                        },
                        ty,
                    )
                }
                UnaryOp::Not => {
                    let (inner_typed, _) = self.compile_expr(inner, Some(&ValueType::Boolean))?;
                    (
                        TypedExpr::Unary {
                            op: UnaryOp::Not,
                            expr: Box::new(inner_typed),
                        },
                        ValueType::Boolean,
                    )
                }
            },
            ExprKind::Binary { op, lhs, rhs } => match op {
                BinaryOp::And | BinaryOp::Or | BinaryOp::Xor => {
                    let (l, _) = self.compile_expr(lhs, Some(&ValueType::Boolean))?;
                    let (r, _) = self.compile_expr(rhs, Some(&ValueType::Boolean))?;
                    (
                        TypedExpr::Binary {
                            op: *op,
                            lhs: Box::new(l),
                            rhs: Box::new(r),
                        },
                        ValueType::Boolean,
                    )
                }
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => {
                    let operand_ty = self.infer_group_type(&[lhs, rhs], expected)?;
                    if !is_integer(&operand_ty) {
                        return Err(err(
                            expr.span,
                            format!(
                                "arithmetic operator requires an integer type, found `{operand_ty}`"
                            ),
                        ));
                    }
                    let (l, _) = self.compile_expr(lhs, Some(&operand_ty))?;
                    let (r, _) = self.compile_expr(rhs, Some(&operand_ty))?;
                    (
                        TypedExpr::Binary {
                            op: *op,
                            lhs: Box::new(l),
                            rhs: Box::new(r),
                        },
                        operand_ty,
                    )
                }
                BinaryOp::Eq
                | BinaryOp::Ne
                | BinaryOp::Lt
                | BinaryOp::Le
                | BinaryOp::Gt
                | BinaryOp::Ge => {
                    let operand_ty = self.infer_group_type(&[lhs, rhs], None)?;
                    if matches!(
                        op,
                        BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge
                    ) && !is_orderable(&operand_ty)
                    {
                        return Err(err(
                            expr.span,
                            format!("type `{operand_ty}` cannot be ordered with `<`/`>`"),
                        ));
                    }
                    let (l, _) = self.compile_expr(lhs, Some(&operand_ty))?;
                    let (r, _) = self.compile_expr(rhs, Some(&operand_ty))?;
                    (
                        TypedExpr::Binary {
                            op: *op,
                            lhs: Box::new(l),
                            rhs: Box::new(r),
                        },
                        ValueType::Boolean,
                    )
                }
            },
            ExprKind::Between {
                expr: target,
                low,
                high,
                negated,
            } => {
                let operand_ty = self.infer_group_type(&[target, low, high], None)?;
                if !is_orderable(&operand_ty) {
                    return Err(err(
                        expr.span,
                        format!("`BETWEEN` is not supported for type `{operand_ty}`"),
                    ));
                }
                let (t, _) = self.compile_expr(target, Some(&operand_ty))?;
                let (l, _) = self.compile_expr(low, Some(&operand_ty))?;
                let (h, _) = self.compile_expr(high, Some(&operand_ty))?;
                (
                    TypedExpr::Between {
                        expr: Box::new(t),
                        low: Box::new(l),
                        high: Box::new(h),
                        negated: *negated,
                    },
                    ValueType::Boolean,
                )
            }
            ExprKind::In {
                expr: target,
                list,
                negated,
            } => {
                let mut group = Vec::with_capacity(1 + list.len());
                group.push(target.as_ref());
                group.extend(list.iter());
                let operand_ty = self.infer_group_type(&group, None)?;
                let (t, _) = self.compile_expr(target, Some(&operand_ty))?;
                let mut items = Vec::with_capacity(list.len());
                for item in list {
                    let (compiled, _) = self.compile_expr(item, Some(&operand_ty))?;
                    items.push(compiled);
                }
                (
                    TypedExpr::In {
                        expr: Box::new(t),
                        list: items,
                        negated: *negated,
                    },
                    ValueType::Boolean,
                )
            }
            ExprKind::Like {
                expr: target,
                pattern,
                negated,
            } => {
                let (t, _) = self.compile_expr(target, Some(&ValueType::String))?;
                let (p, _) = self.compile_expr(pattern, Some(&ValueType::String))?;
                (
                    TypedExpr::Like {
                        expr: Box::new(t),
                        pattern: Box::new(p),
                        negated: *negated,
                    },
                    ValueType::Boolean,
                )
            }
            ExprKind::Case {
                operand,
                whens,
                else_expr,
            } => {
                let Some(else_ast) = else_expr else {
                    return Err(err(
                        expr.span,
                        "`CASE` expression requires an `ELSE` branch",
                    ));
                };
                let mut result_group: Vec<&Expr> = whens.iter().map(|(_, r)| r).collect();
                result_group.push(else_ast);
                let result_ty = self.infer_group_type(&result_group, expected)?;

                let compiled_operand = if let Some(op_ast) = operand {
                    let mut cond_group: Vec<&Expr> = Vec::with_capacity(1 + whens.len());
                    cond_group.push(op_ast);
                    cond_group.extend(whens.iter().map(|(c, _)| c));
                    let cond_ty = self.infer_group_type(&cond_group, None)?;
                    let (op_typed, _) = self.compile_expr(op_ast, Some(&cond_ty))?;
                    Some((Box::new(op_typed), cond_ty))
                } else {
                    None
                };

                let mut compiled_whens = Vec::with_capacity(whens.len());
                for (cond_ast, res_ast) in whens {
                    let cond_expected = compiled_operand
                        .as_ref()
                        .map_or(&ValueType::Boolean, |(_, ty)| ty);
                    let (c, _) = self.compile_expr(cond_ast, Some(cond_expected))?;
                    let (r, _) = self.compile_expr(res_ast, Some(&result_ty))?;
                    compiled_whens.push((c, r));
                }
                let (else_typed, _) = self.compile_expr(else_ast, Some(&result_ty))?;
                (
                    TypedExpr::Case {
                        operand: compiled_operand.map(|(op, _)| op),
                        whens: compiled_whens,
                        else_expr: Box::new(else_typed),
                    },
                    result_ty,
                )
            }
            ExprKind::Cast {
                expr: inner,
                target,
            } => {
                let (inner_typed, source_ty) = self.compile_expr(inner, None)?;
                if !can_cast(&source_ty, target) {
                    return Err(err(
                        expr.span,
                        format!("cannot cast `{source_ty}` to `{target}`"),
                    ));
                }
                (
                    TypedExpr::Cast {
                        expr: Box::new(inner_typed),
                        source_ty,
                        target_ty: target.clone(),
                    },
                    target.clone(),
                )
            }
            ExprKind::Call { name, args } => self.compile_call(name, args, expr.span, expected)?,
        };

        if let Some(exp) = expected
            && &ty != exp
        {
            return Err(err(
                expr.span,
                format!("type mismatch: expected `{exp}`, found `{ty}`"),
            ));
        }

        Ok((typed, ty))
    }

    fn compile_call(
        &self,
        name: &str,
        args: &[Expr],
        span: Span,
        expected: Option<&ValueType>,
    ) -> Result<(TypedExpr, ValueType), QueryError> {
        if name.eq_ignore_ascii_case("IF") {
            expect_argc(name, args, 3, span)?;
            let (cond, _) = self.compile_expr(&args[0], Some(&ValueType::Boolean))?;
            let branch_ty = self.infer_group_type(&[&args[1], &args[2]], expected)?;
            let (t, _) = self.compile_expr(&args[1], Some(&branch_ty))?;
            let (f, _) = self.compile_expr(&args[2], Some(&branch_ty))?;
            return Ok((
                TypedExpr::Call {
                    func: BuiltinFunc::If,
                    args: alloc::vec![cond, t, f],
                    arg_types: alloc::vec![
                        ValueType::Boolean,
                        branch_ty.clone(),
                        branch_ty.clone()
                    ],
                },
                branch_ty,
            ));
        }
        if name.eq_ignore_ascii_case("ABS") {
            expect_argc(name, args, 1, span)?;
            let (arg, ty) = self.compile_expr(&args[0], expected)?;
            if !is_integer(&ty) {
                return Err(err(
                    args[0].span,
                    format!("`ABS` requires an integer argument, found `{ty}`"),
                ));
            }
            return Ok((
                TypedExpr::Call {
                    func: BuiltinFunc::Abs,
                    args: alloc::vec![arg],
                    arg_types: alloc::vec![ty.clone()],
                },
                ty,
            ));
        }
        if name.eq_ignore_ascii_case("LEAST") || name.eq_ignore_ascii_case("GREATEST") {
            if args.is_empty() {
                return Err(err(span, format!("`{name}` requires at least 1 argument")));
            }
            let refs: Vec<&Expr> = args.iter().collect();
            let ty = self.infer_group_type(&refs, expected)?;
            if !is_orderable(&ty) {
                return Err(err(
                    span,
                    format!("`{name}` is not supported for type `{ty}`"),
                ));
            }
            let mut compiled = Vec::with_capacity(args.len());
            let mut types = Vec::with_capacity(args.len());
            for arg in args {
                let (a, _) = self.compile_expr(arg, Some(&ty))?;
                compiled.push(a);
                types.push(ty.clone());
            }
            let func = if name.eq_ignore_ascii_case("LEAST") {
                BuiltinFunc::Least
            } else {
                BuiltinFunc::Greatest
            };
            return Ok((
                TypedExpr::Call {
                    func,
                    args: compiled,
                    arg_types: types,
                },
                ty,
            ));
        }
        if name.eq_ignore_ascii_case("CHAR_LENGTH") {
            expect_argc(name, args, 1, span)?;
            let (arg, _) = self.compile_expr(&args[0], Some(&ValueType::String))?;
            return Ok((
                TypedExpr::Call {
                    func: BuiltinFunc::CharLength,
                    args: alloc::vec![arg],
                    arg_types: alloc::vec![ValueType::String],
                },
                ValueType::Uint64,
            ));
        }
        if name.eq_ignore_ascii_case("CONCAT") {
            if args.is_empty() {
                return Err(err(span, "`CONCAT` requires at least 1 argument"));
            }
            let mut compiled = Vec::with_capacity(args.len());
            let mut types = Vec::with_capacity(args.len());
            for arg in args {
                let (a, ty) = self.compile_expr(arg, None)?;
                compiled.push(a);
                types.push(ty);
            }
            return Ok((
                TypedExpr::Call {
                    func: BuiltinFunc::Concat,
                    args: compiled,
                    arg_types: types,
                },
                ValueType::String,
            ));
        }
        if name.eq_ignore_ascii_case("LOWER") || name.eq_ignore_ascii_case("UPPER") {
            expect_argc(name, args, 1, span)?;
            let (arg, _) = self.compile_expr(&args[0], Some(&ValueType::String))?;
            let func = if name.eq_ignore_ascii_case("LOWER") {
                BuiltinFunc::Lower
            } else {
                BuiltinFunc::Upper
            };
            return Ok((
                TypedExpr::Call {
                    func,
                    args: alloc::vec![arg],
                    arg_types: alloc::vec![ValueType::String],
                },
                ValueType::String,
            ));
        }
        Err(err(span, format!("unknown function `{name}`")))
    }

    /// 複数式で共通の型を決める。`expected` があればそれを優先し、なければ非リテラル式から具象型を推論する。
    fn infer_group_type(
        &self,
        exprs: &[&Expr],
        expected: Option<&ValueType>,
    ) -> Result<ValueType, QueryError> {
        if let Some(exp) = expected {
            return Ok(exp.clone());
        }
        for e in exprs {
            if !is_ambiguous_literal(e) {
                let (_, ty) = self.compile_expr(e, None)?;
                return Ok(ty);
            }
        }
        if let Some(first) = exprs.first() {
            let (_, ty) = self.compile_expr(first, None)?;
            return Ok(ty);
        }
        unreachable!("空の式グループは渡されない")
    }
}

fn is_ambiguous_literal(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Int(_) | ExprKind::Str(_) => true,
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr,
        } => is_ambiguous_literal(expr),
        ExprKind::Binary {
            op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod,
            lhs,
            rhs,
        } => is_ambiguous_literal(lhs) && is_ambiguous_literal(rhs),
        _ => false,
    }
}

fn is_integer(ty: &ValueType) -> bool {
    matches!(
        ty,
        ValueType::Uint8
            | ValueType::Uint16
            | ValueType::Uint32
            | ValueType::Uint64
            | ValueType::Int8
            | ValueType::Int16
            | ValueType::Int32
            | ValueType::Int64
    )
}

fn is_signed_integer(ty: &ValueType) -> bool {
    matches!(
        ty,
        ValueType::Int8 | ValueType::Int16 | ValueType::Int32 | ValueType::Int64
    )
}

fn is_orderable(ty: &ValueType) -> bool {
    is_integer(ty) || matches!(ty, ValueType::String)
}

fn can_cast(from: &ValueType, to: &ValueType) -> bool {
    if from == to {
        return true;
    }
    match (from, to) {
        (f, ValueType::String) if !matches!(f, ValueType::Empty) => true,
        (f, t) if is_integer(f) && is_integer(t) => true,
        (ValueType::Boolean, t) if is_integer(t) => true,
        (f, ValueType::Boolean) if is_integer(f) => true,
        _ => false,
    }
}

fn resolve_enum_variant(name: &str, variants: &[String], span: Span) -> Result<u8, QueryError> {
    variants
        .iter()
        .position(|v| v == name)
        .and_then(|idx| u8::try_from(idx).ok())
        .ok_or_else(|| {
            err(
                span,
                format!(
                    "unknown enum variant `{name}` (expected one of: {})",
                    variants.join(", ")
                ),
            )
        })
}

fn expect_argc(name: &str, args: &[Expr], expected: usize, span: Span) -> Result<(), QueryError> {
    if args.len() != expected {
        return Err(err(
            span,
            format!(
                "`{name}` expects {expected} argument(s), got {}",
                args.len()
            ),
        ));
    }
    Ok(())
}

fn err(span: Span, message: impl Into<String>) -> QueryError {
    QueryError::InvalidExpression {
        position: span.start,
        message: message.into(),
    }
}
