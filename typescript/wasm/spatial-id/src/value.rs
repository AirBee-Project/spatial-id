use js_sys::{RangeError, TypeError};
use spatial_id::collection::ValueType;
use spatial_id::query::QueryError;
use spatial_id::query::expr::ExprValue;
use std::sync::{Arc, OnceLock};
use wasm_bindgen::prelude::*;

/// SpatialIdMap と Query の値として持つ、DiskValue で表せる JS の値。
///
/// 128 ビットの整数を除く DiskValue のうち、JS のプリミティブで表せるものに限る。
/// 整数は `Number.isSafeInteger` を満たすものだけを持つ。
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Value {
    /// `()`。JS では `undefined`。
    Empty,
    Bool(bool),
    Int(i64),
    String(Arc<str>),
}

impl Value {
    const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

    /// `Number.isSafeInteger` を満たす数値を整数に直す。
    pub(crate) fn safe_integer(n: f64) -> Option<i64> {
        (n.fract() == 0.0 && n.abs() <= Self::MAX_SAFE_INTEGER as f64).then_some(n as i64)
    }

    pub(crate) fn parse_int<T: TryFrom<i64>>(value: f64, name: &str) -> Result<T, JsError> {
        Self::safe_integer(value)
            .and_then(|n| T::try_from(n).ok())
            .ok_or_else(|| JsError::new(&format!("{name} is out of range: {value}")))
    }

    /// 安全な整数の範囲を超えると `None`。
    pub(crate) fn int(n: i64) -> Option<Self> {
        (n.abs() <= Self::MAX_SAFE_INTEGER).then_some(Self::Int(n))
    }

    pub(crate) fn to_js(&self) -> JsValue {
        match self {
            Self::Empty => JsValue::UNDEFINED,
            Self::Bool(b) => JsValue::from_bool(*b),
            Self::Int(n) => JsValue::from_f64(*n as f64),
            Self::String(s) => JsValue::from_str(s),
        }
    }

    pub(crate) fn value_type(&self) -> ValueType {
        match self {
            Self::Empty => ValueType::Empty,
            Self::Bool(_) => ValueType::Boolean,
            Self::Int(_) => ValueType::Int64,
            Self::String(_) => ValueType::String,
        }
    }

    pub(crate) fn to_expr_value_as(&self, ty: &ValueType) -> Result<ExprValue, JsErrorKind> {
        match (self, ty) {
            (Self::Empty, ValueType::Empty) => Ok(ExprValue::Empty),
            (Self::Bool(b), ValueType::Boolean) => Ok(ExprValue::Bool(*b)),
            (Self::String(s), ValueType::String) => Ok(ExprValue::String(s.to_string())),
            (Self::String(s), ValueType::Enum(variants)) => variants
                .iter()
                .position(|v| v == s.as_ref())
                .and_then(|i| u8::try_from(i).ok())
                .map(ExprValue::Enum)
                .ok_or(JsErrorKind::Type("value is not a valid enum variant")),
            (Self::Int(n), _) => ExprValue::from_int_literal(i128::from(*n), ty).ok_or(
                JsErrorKind::Type("a query value is out of range for the expected integer type"),
            ),
            _ => Err(JsErrorKind::Type(
                "query value type does not match expression input type",
            )),
        }
    }

    pub(crate) fn from_expr_value(value: ExprValue, ty: &ValueType) -> Result<Self, JsErrorKind> {
        match value {
            ExprValue::Empty => Ok(Self::Empty),
            ExprValue::Bool(b) => Ok(Self::Bool(b)),
            ExprValue::String(s) => Ok(Self::String(Arc::from(s))),
            ExprValue::Enum(idx) => match ty {
                ValueType::Enum(variants) => variants
                    .get(usize::from(idx))
                    .map(|s| Self::String(Arc::from(s.as_str())))
                    .ok_or(JsErrorKind::Type("invalid enum variant index")),
                _ => Err(JsErrorKind::Type("unexpected enum value")),
            },
            other => {
                let n = other
                    .as_i128()
                    .and_then(|v| i64::try_from(v).ok())
                    .and_then(Self::int)
                    .ok_or(JsErrorKind::Range(
                        "a query value exceeds the safe integer range",
                    ))?;
                Ok(n)
            }
        }
    }
}

impl TryFrom<&JsValue> for Value {
    type Error = JsValue;

    fn try_from(value: &JsValue) -> Result<Self, Self::Error> {
        if let Some(n) = value.as_f64() {
            return Self::safe_integer(n)
                .map(Self::Int)
                .ok_or_else(|| TypeError::new("a number value must be a safe integer").into());
        }
        if let Some(s) = value.as_string() {
            return Ok(Self::String(Arc::from(s)));
        }
        if let Some(b) = value.as_bool() {
            return Ok(Self::Bool(b));
        }
        if value.is_undefined() {
            return Ok(Self::Empty);
        }
        Err(TypeError::new("value must be a safe integer, string, boolean, or undefined").into())
    }
}

/// 評価中に起きる、JS の標準エラーとして投げる失敗。
#[derive(Clone, Copy)]
pub(crate) enum JsErrorKind {
    Type(&'static str),
    Range(&'static str),
}

impl From<JsErrorKind> for JsValue {
    fn from(kind: JsErrorKind) -> Self {
        match kind {
            JsErrorKind::Type(msg) => TypeError::new(msg).into(),
            JsErrorKind::Range(msg) => RangeError::new(msg).into(),
        }
    }
}

/// Query の評価中に起きた失敗を、評価を終えてから JS の標準エラーとして投げるために持つ。
///
/// 失敗を検知した時点で [`QueryError::SourceRead`] を返して評価を打ち切り、元のエラー種別はここに覚えておく。
#[derive(Clone, Default)]
pub(crate) struct Failure(Arc<OnceLock<JsErrorKind>>);

impl Failure {
    /// 最初の失敗だけを記録し、[`QueryError::SourceRead`] を返して評価を打ち切る。
    pub(crate) fn fail(&self, error: JsErrorKind) -> QueryError {
        let _ = self.0.set(error);
        QueryError::SourceRead(String::new())
    }

    pub(crate) fn take(&self) -> Option<JsValue> {
        self.0.get().copied().map(JsValue::from)
    }
}
