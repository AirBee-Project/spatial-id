use super::CompiledExpr;
use super::ast::{BinaryOp, UnaryOp};
use super::eval::{BuiltinFunc, TypedExpr};
use crate::collection::{DiskValue, ValueType};
use crate::error::QueryError;
use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;
use core::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Rem, Sub};

mod private {
    pub trait Sealed {}
}

/// 整数型の [`DiskValue`]。
pub trait ExprInt: DiskValue + private::Sealed {}

/// 符号付き整数型の [`DiskValue`]。
pub trait ExprSignedInt: ExprInt {}

/// 大小比較（`<` / `>` / `BETWEEN` / `LEAST` / `GREATEST`）できる [`DiskValue`]。
pub trait ExprOrderable: DiskValue + private::Sealed {}

/// `S` から `Self` への `CAST` が可能な型関係。
pub trait ExprCastFrom<S: DiskValue>: DiskValue + private::Sealed {}

macro_rules! impl_expr_int {
    ($($t:ty),* $(,)?) => {$(
        impl private::Sealed for $t {}
        impl ExprInt for $t {}
        impl ExprOrderable for $t {}
    )*};
}

impl_expr_int!(u8, u16, u32, u64, i8, i16, i32, i64);

impl ExprSignedInt for i8 {}
impl ExprSignedInt for i16 {}
impl ExprSignedInt for i32 {}
impl ExprSignedInt for i64 {}

impl private::Sealed for bool {}
impl private::Sealed for String {}
impl ExprOrderable for String {}

// Cast 許可組み合わせ
impl<S: ExprInt, T: ExprInt> ExprCastFrom<S> for T {}
impl<T: ExprInt> ExprCastFrom<bool> for T {}
impl<S: ExprInt> ExprCastFrom<S> for bool {}
impl<S: DiskValue> ExprCastFrom<S> for String {}

/// [`Query::filter`](crate::query::Query::filter) と [`Query::map`](crate::query::Query::map) に渡せる式。
///
/// 式文字列（`&str`）と型安全な [`Expr<V, O>`] のどちらでも渡せる。
pub trait IntoExpr<V: DiskValue, O: DiskValue>: sealed_expr::Sealed {
    #[doc(hidden)]
    fn into_compiled(self) -> Result<CompiledExpr, QueryError>;
}

mod sealed_expr {
    use super::Expr;
    use crate::collection::DiskValue;
    use alloc::string::String;

    pub trait Sealed {}
    impl Sealed for &str {}
    impl Sealed for &String {}
    impl Sealed for String {}
    impl<V: DiskValue, O: DiskValue> Sealed for Expr<V, O> {}
    impl<V: DiskValue, O: DiskValue> Sealed for &Expr<V, O> {}
}

impl<V: DiskValue, O: DiskValue> IntoExpr<V, O> for &str {
    fn into_compiled(self) -> Result<CompiledExpr, QueryError> {
        CompiledExpr::compile(self, V::value_type(), Some(&O::value_type()))
    }
}

impl<V: DiskValue, O: DiskValue> IntoExpr<V, O> for &String {
    fn into_compiled(self) -> Result<CompiledExpr, QueryError> {
        CompiledExpr::compile(self.as_str(), V::value_type(), Some(&O::value_type()))
    }
}

impl<V: DiskValue, O: DiskValue> IntoExpr<V, O> for String {
    fn into_compiled(self) -> Result<CompiledExpr, QueryError> {
        CompiledExpr::compile(&self, V::value_type(), Some(&O::value_type()))
    }
}

impl<V: DiskValue, O: DiskValue> IntoExpr<V, O> for Expr<V, O> {
    fn into_compiled(self) -> Result<CompiledExpr, QueryError> {
        Ok(CompiledExpr::from_typed(
            self.inner,
            V::value_type(),
            O::value_type(),
        ))
    }
}

impl<V: DiskValue, O: DiskValue> IntoExpr<V, O> for &Expr<V, O> {
    fn into_compiled(self) -> Result<CompiledExpr, QueryError> {
        Ok(CompiledExpr::from_typed(
            self.inner.clone(),
            V::value_type(),
            O::value_type(),
        ))
    }
}

/// 入力 `V` から出力 `O` を計算する、型安全な式。
pub struct Expr<V, O> {
    inner: TypedExpr,
    _marker: PhantomData<fn(V) -> O>,
}

impl<V, O> Clone for Expr<V, O> {
    fn clone(&self) -> Self {
        Self::from_typed(self.inner.clone())
    }
}

impl<V, O> core::fmt::Debug for Expr<V, O> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Expr").field(&self.inner).finish()
    }
}

impl<V, O> Expr<V, O> {
    fn from_typed(inner: TypedExpr) -> Self {
        Self {
            inner,
            _marker: PhantomData,
        }
    }
}

/// メソッドや演算子に渡せるオペランド（[`Expr<V, T>`]、`&Expr<V, T>`、または定数値 `T` / `&str`）。
pub trait IntoOperand<V, T>: sealed_operand::Sealed {
    #[doc(hidden)]
    fn into_expr(self) -> Expr<V, T>;
}

mod sealed_operand {
    use super::Expr;
    use crate::collection::DiskValue;

    pub trait Sealed {}
    impl<V, T> Sealed for Expr<V, T> {}
    impl<V, T> Sealed for &Expr<V, T> {}
    impl<T: DiskValue> Sealed for T {}
    impl Sealed for &str {}
}

impl<V, T> IntoOperand<V, T> for Expr<V, T> {
    fn into_expr(self) -> Expr<V, T> {
        self
    }
}

impl<V, T> IntoOperand<V, T> for &Expr<V, T> {
    fn into_expr(self) -> Expr<V, T> {
        self.clone()
    }
}

impl<V, T: DiskValue> IntoOperand<V, T> for T {
    fn into_expr(self) -> Expr<V, T> {
        lit(self)
    }
}

impl<V> IntoOperand<V, String> for &str {
    fn into_expr(self) -> Expr<V, String> {
        lit(self.to_string())
    }
}

/// クエリの入力値 `value` を表す式を返す。
pub fn value<V: DiskValue>() -> Expr<V, V> {
    assert!(
        !matches!(V::value_type(), ValueType::Empty),
        "value of type `empty` cannot be used in expressions"
    );
    Expr::from_typed(TypedExpr::Value)
}

/// 定数値を表す式を返す。
pub fn lit<V, T: DiskValue>(value: T) -> Expr<V, T> {
    assert!(
        !matches!(T::value_type(), ValueType::Empty),
        "empty type is not supported in expressions"
    );
    Expr::from_typed(TypedExpr::Const(value.to_expr_value()))
}

/// `IF(cond, then_expr, else_expr)` に対応する条件分岐式を作る。
pub fn if_else<V, O: DiskValue>(
    cond: impl IntoOperand<V, bool>,
    then_expr: impl IntoOperand<V, O>,
    else_expr: impl IntoOperand<V, O>,
) -> Expr<V, O> {
    let ty = O::value_type();
    Expr::from_typed(TypedExpr::Call {
        func: BuiltinFunc::If,
        args: vec![
            cond.into_expr().inner,
            then_expr.into_expr().inner,
            else_expr.into_expr().inner,
        ],
        arg_types: vec![ValueType::Boolean, ty.clone(), ty],
    })
}

/// `CASE WHEN ... THEN ... ELSE ... END` を組み立てるビルダーを開始する。
pub fn when<V, O: DiskValue>(
    cond: impl IntoOperand<V, bool>,
    result: impl IntoOperand<V, O>,
) -> CaseBuilder<V, O> {
    CaseBuilder {
        whens: vec![(cond.into_expr().inner, result.into_expr().inner)],
        _marker: PhantomData,
    }
}

/// [`when`] から始まる `CASE` 式のビルダー。[`otherwise`](Self::otherwise) で完結する。
pub struct CaseBuilder<V, O> {
    whens: Vec<(TypedExpr, TypedExpr)>,
    _marker: PhantomData<fn(V) -> O>,
}

impl<V, O: DiskValue> CaseBuilder<V, O> {
    /// `WHEN cond THEN result` 分岐を追加する。
    pub fn when(mut self, cond: impl IntoOperand<V, bool>, result: impl IntoOperand<V, O>) -> Self {
        self.whens
            .push((cond.into_expr().inner, result.into_expr().inner));
        self
    }

    /// `ELSE default END` を指定して [`Expr<V, O>`] を完成させる。
    pub fn otherwise(self, default: impl IntoOperand<V, O>) -> Expr<V, O> {
        Expr::from_typed(TypedExpr::Case {
            operand: None,
            whens: self.whens,
            else_expr: Box::new(default.into_expr().inner),
        })
    }
}

/// 複数の式のうち最小の値を返す（`LEAST`）。
pub fn least<V, T: ExprOrderable>(
    first: impl IntoOperand<V, T>,
    rest: impl IntoIterator<Item = impl IntoOperand<V, T>>,
) -> Expr<V, T> {
    let ty = T::value_type();
    let mut args = vec![first.into_expr().inner];
    args.extend(rest.into_iter().map(|a| a.into_expr().inner));
    let arg_types = vec![ty; args.len()];
    Expr::from_typed(TypedExpr::Call {
        func: BuiltinFunc::Least,
        args,
        arg_types,
    })
}

/// 複数の式のうち最大の値を返す（`GREATEST`）。
pub fn greatest<V, T: ExprOrderable>(
    first: impl IntoOperand<V, T>,
    rest: impl IntoIterator<Item = impl IntoOperand<V, T>>,
) -> Expr<V, T> {
    let ty = T::value_type();
    let mut args = vec![first.into_expr().inner];
    args.extend(rest.into_iter().map(|a| a.into_expr().inner));
    let arg_types = vec![ty; args.len()];
    Expr::from_typed(TypedExpr::Call {
        func: BuiltinFunc::Greatest,
        args,
        arg_types,
    })
}

impl<V, T: DiskValue> Expr<V, T> {
    /// 等値比較（`=`）。
    pub fn eq(&self, rhs: impl IntoOperand<V, T>) -> Expr<V, bool> {
        binary_expr(BinaryOp::Eq, self.clone(), rhs.into_expr())
    }

    /// 非等値比較（`!=`）。
    pub fn ne(&self, rhs: impl IntoOperand<V, T>) -> Expr<V, bool> {
        binary_expr(BinaryOp::Ne, self.clone(), rhs.into_expr())
    }

    /// いずれかの値と一致するか（`IN (...)`）。
    pub fn is_in(&self, list: impl IntoIterator<Item = impl IntoOperand<V, T>>) -> Expr<V, bool> {
        Expr::from_typed(TypedExpr::In {
            expr: Box::new(self.inner.clone()),
            list: list.into_iter().map(|x| x.into_expr().inner).collect(),
            negated: false,
        })
    }

    /// いずれの値とも一致しないか（`NOT IN (...)`）。
    pub fn not_in(&self, list: impl IntoIterator<Item = impl IntoOperand<V, T>>) -> Expr<V, bool> {
        Expr::from_typed(TypedExpr::In {
            expr: Box::new(self.inner.clone()),
            list: list.into_iter().map(|x| x.into_expr().inner).collect(),
            negated: true,
        })
    }

    /// 別の [`DiskValue`] 型へ変換する（`CAST(... AS ...)`）。
    pub fn cast<Target: ExprCastFrom<T>>(&self) -> Expr<V, Target> {
        Expr::from_typed(TypedExpr::Cast {
            expr: Box::new(self.inner.clone()),
            source_ty: T::value_type(),
            target_ty: Target::value_type(),
        })
    }
}

impl<V, T: ExprOrderable> Expr<V, T> {
    /// 小なり比較（`<`）。
    pub fn lt(&self, rhs: impl IntoOperand<V, T>) -> Expr<V, bool> {
        binary_expr(BinaryOp::Lt, self.clone(), rhs.into_expr())
    }

    /// 以下比較（`<=`）。
    pub fn le(&self, rhs: impl IntoOperand<V, T>) -> Expr<V, bool> {
        binary_expr(BinaryOp::Le, self.clone(), rhs.into_expr())
    }

    /// 大なり比較（`>`）。
    pub fn gt(&self, rhs: impl IntoOperand<V, T>) -> Expr<V, bool> {
        binary_expr(BinaryOp::Gt, self.clone(), rhs.into_expr())
    }

    /// 以上比較（`>=`）。
    pub fn ge(&self, rhs: impl IntoOperand<V, T>) -> Expr<V, bool> {
        binary_expr(BinaryOp::Ge, self.clone(), rhs.into_expr())
    }

    /// 閉区間 `[low, high]` に含まれるか（`BETWEEN low AND high`）。
    pub fn between(
        &self,
        low: impl IntoOperand<V, T>,
        high: impl IntoOperand<V, T>,
    ) -> Expr<V, bool> {
        Expr::from_typed(TypedExpr::Between {
            expr: Box::new(self.inner.clone()),
            low: Box::new(low.into_expr().inner),
            high: Box::new(high.into_expr().inner),
            negated: false,
        })
    }

    /// 閉区間 `[low, high]` の外にあるか（`NOT BETWEEN low AND high`）。
    pub fn not_between(
        &self,
        low: impl IntoOperand<V, T>,
        high: impl IntoOperand<V, T>,
    ) -> Expr<V, bool> {
        Expr::from_typed(TypedExpr::Between {
            expr: Box::new(self.inner.clone()),
            low: Box::new(low.into_expr().inner),
            high: Box::new(high.into_expr().inner),
            negated: true,
        })
    }
}

impl<V, T: ExprInt> Expr<V, T> {
    /// 絶対値（`ABS`、飽和演算）。
    pub fn abs(&self) -> Expr<V, T> {
        Expr::from_typed(TypedExpr::Call {
            func: BuiltinFunc::Abs,
            args: vec![self.inner.clone()],
            arg_types: vec![T::value_type()],
        })
    }
}

impl<V> Expr<V, bool> {
    /// 論理積（`AND`、短絡評価）。
    pub fn and(&self, rhs: impl IntoOperand<V, bool>) -> Expr<V, bool> {
        binary_expr(BinaryOp::And, self.clone(), rhs.into_expr())
    }

    /// 論理和（`OR`、短絡評価）。
    pub fn or(&self, rhs: impl IntoOperand<V, bool>) -> Expr<V, bool> {
        binary_expr(BinaryOp::Or, self.clone(), rhs.into_expr())
    }

    /// 排他的論理和（`XOR`）。
    pub fn xor(&self, rhs: impl IntoOperand<V, bool>) -> Expr<V, bool> {
        binary_expr(BinaryOp::Xor, self.clone(), rhs.into_expr())
    }
}

impl<V> Expr<V, String> {
    /// パターン照合（`LIKE`）。
    pub fn like(&self, pattern: impl IntoOperand<V, String>) -> Expr<V, bool> {
        Expr::from_typed(TypedExpr::Like {
            expr: Box::new(self.inner.clone()),
            pattern: Box::new(pattern.into_expr().inner),
            negated: false,
        })
    }

    /// パターン否定照合（`NOT LIKE`）。
    pub fn not_like(&self, pattern: impl IntoOperand<V, String>) -> Expr<V, bool> {
        Expr::from_typed(TypedExpr::Like {
            expr: Box::new(self.inner.clone()),
            pattern: Box::new(pattern.into_expr().inner),
            negated: true,
        })
    }

    /// 文字数（`CHAR_LENGTH`）。
    pub fn char_length(&self) -> Expr<V, u64> {
        Expr::from_typed(TypedExpr::Call {
            func: BuiltinFunc::CharLength,
            args: vec![self.inner.clone()],
            arg_types: vec![ValueType::String],
        })
    }

    /// 小文字化（`LOWER`）。
    pub fn to_lowercase(&self) -> Expr<V, String> {
        Expr::from_typed(TypedExpr::Call {
            func: BuiltinFunc::Lower,
            args: vec![self.inner.clone()],
            arg_types: vec![ValueType::String],
        })
    }

    /// 大文字化（`UPPER`）。
    pub fn to_uppercase(&self) -> Expr<V, String> {
        Expr::from_typed(TypedExpr::Call {
            func: BuiltinFunc::Upper,
            args: vec![self.inner.clone()],
            arg_types: vec![ValueType::String],
        })
    }

    /// 文字列を連結する（`CONCAT`）。
    pub fn concat(&self, rhs: impl IntoOperand<V, String>) -> Expr<V, String> {
        Expr::from_typed(TypedExpr::Call {
            func: BuiltinFunc::Concat,
            args: vec![self.inner.clone(), rhs.into_expr().inner],
            arg_types: vec![ValueType::String, ValueType::String],
        })
    }
}

fn binary_expr<V, In, Out>(op: BinaryOp, lhs: Expr<V, In>, rhs: Expr<V, In>) -> Expr<V, Out> {
    Expr::from_typed(TypedExpr::Binary {
        op,
        lhs: Box::new(lhs.inner),
        rhs: Box::new(rhs.inner),
    })
}

macro_rules! impl_arith_op {
    ($trait:ident, $method:ident, $op:ident) => {
        impl<V, T: ExprInt, R: IntoOperand<V, T>> $trait<R> for Expr<V, T> {
            type Output = Expr<V, T>;

            fn $method(self, rhs: R) -> Self::Output {
                binary_expr(BinaryOp::$op, self, rhs.into_expr())
            }
        }

        impl<V, T: ExprInt, R: IntoOperand<V, T>> $trait<R> for &Expr<V, T> {
            type Output = Expr<V, T>;

            fn $method(self, rhs: R) -> Self::Output {
                binary_expr(BinaryOp::$op, self.clone(), rhs.into_expr())
            }
        }
    };
}

impl_arith_op!(Add, add, Add);
impl_arith_op!(Sub, sub, Sub);
impl_arith_op!(Mul, mul, Mul);
impl_arith_op!(Div, div, Div);
impl_arith_op!(Rem, rem, Mod);

impl<V, T: ExprSignedInt> Neg for Expr<V, T> {
    type Output = Expr<V, T>;

    fn neg(self) -> Self::Output {
        Expr::from_typed(TypedExpr::Unary {
            op: UnaryOp::Neg,
            expr: Box::new(self.inner),
        })
    }
}

impl<V, T: ExprSignedInt> Neg for &Expr<V, T> {
    type Output = Expr<V, T>;

    fn neg(self) -> Self::Output {
        Expr::from_typed(TypedExpr::Unary {
            op: UnaryOp::Neg,
            expr: Box::new(self.inner.clone()),
        })
    }
}

impl<V> Not for Expr<V, bool> {
    type Output = Expr<V, bool>;

    fn not(self) -> Self::Output {
        Expr::from_typed(TypedExpr::Unary {
            op: UnaryOp::Not,
            expr: Box::new(self.inner),
        })
    }
}

impl<V> Not for &Expr<V, bool> {
    type Output = Expr<V, bool>;

    fn not(self) -> Self::Output {
        Expr::from_typed(TypedExpr::Unary {
            op: UnaryOp::Not,
            expr: Box::new(self.inner.clone()),
        })
    }
}

macro_rules! impl_bool_bit_op {
    ($trait:ident, $method:ident, $op:ident) => {
        impl<V, R: IntoOperand<V, bool>> $trait<R> for Expr<V, bool> {
            type Output = Expr<V, bool>;

            fn $method(self, rhs: R) -> Self::Output {
                binary_expr(BinaryOp::$op, self, rhs.into_expr())
            }
        }

        impl<V, R: IntoOperand<V, bool>> $trait<R> for &Expr<V, bool> {
            type Output = Expr<V, bool>;

            fn $method(self, rhs: R) -> Self::Output {
                binary_expr(BinaryOp::$op, self.clone(), rhs.into_expr())
            }
        }
    };
}

impl_bool_bit_op!(BitAnd, bitand, And);
impl_bool_bit_op!(BitOr, bitor, Or);
impl_bool_bit_op!(BitXor, bitxor, Xor);
