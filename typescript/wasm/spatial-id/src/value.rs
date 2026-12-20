use js_sys::{RangeError, TypeError};
use spatial_id::query::QueryError;
use spatial_id::query::plan::QueryValue;
use std::sync::{Arc, OnceLock};
use wasm_bindgen::prelude::*;

/// SpatialIdMap と Query の値として持つ、DiskValue で表せる JS の値。
pub(crate) type Value = QueryValue;

const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// `Number.isSafeInteger` を満たす数値を整数に直す。
pub(crate) fn safe_integer(n: f64) -> Option<i64> {
    (n.fract() == 0.0 && n.abs() <= MAX_SAFE_INTEGER as f64).then_some(n as i64)
}

/// 安全な整数の範囲を超えると `None`。
pub(crate) fn safe_int(n: i64) -> Option<Value> {
    (n.abs() <= MAX_SAFE_INTEGER).then_some(Value::Int(n))
}

/// 値が JS の安全な整数の範囲に収まるか確かめる。
pub(crate) fn check_safe(value: Value) -> Result<Value, JsErrorKind> {
    match value {
        Value::Int(n) if n.abs() > MAX_SAFE_INTEGER => Err(JsErrorKind::Range(
            "a query value exceeds the safe integer range",
        )),
        Value::Uint(_) => Err(JsErrorKind::Range(
            "a query value exceeds the safe integer range",
        )),
        other => Ok(other),
    }
}

pub(crate) fn to_js(value: &Value) -> JsValue {
    match value {
        Value::Empty => JsValue::UNDEFINED,
        Value::Bool(b) => JsValue::from_bool(*b),
        Value::Int(n) => JsValue::from_f64(*n as f64),
        Value::Uint(n) => JsValue::from_f64(*n as f64),
        Value::String(s) => JsValue::from_str(s),
    }
}

pub(crate) fn from_js(value: &JsValue) -> Result<Value, JsValue> {
    if let Some(n) = value.as_f64() {
        return safe_integer(n)
            .map(Value::Int)
            .ok_or_else(|| TypeError::new("a number value must be a safe integer").into());
    }
    if let Some(s) = value.as_string() {
        return Ok(Value::String(Arc::from(s)));
    }
    if let Some(b) = value.as_bool() {
        return Ok(Value::Bool(b));
    }
    if value.is_undefined() {
        return Ok(Value::Empty);
    }
    Err(TypeError::new("value must be a safe integer, string, boolean, or undefined").into())
}

/// 評価中に起きる、JS の標準エラーとして投げる失敗。
#[derive(Clone, Copy)]
pub(crate) enum JsErrorKind {
    Range(&'static str),
}

impl From<JsErrorKind> for JsValue {
    fn from(kind: JsErrorKind) -> Self {
        match kind {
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
