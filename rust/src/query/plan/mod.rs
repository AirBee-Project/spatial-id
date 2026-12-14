#[cfg(test)]
mod test;

use crate::collection::{DiskValue, ValueType};
use crate::query::QueryNode;
use crate::query::merge_policy::{Average, KeepExisting, Max, Min, Overwrite, SaturatingSub, Sum};
use crate::query::{
    FalloffPattern, Query, QueryError, QueryIter, ReadAsync, ReadMode, ReadSync, SafeValue, Source,
    SyncSource, Template, UnaryOperator,
};
use crate::{Error, RangeId, Side};
use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use core::ops::{Add, Div, Mul, Rem, Sub};
use hashbrown::HashMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

const PLAN_VERSION: u32 = 1;

/// 言語をまたいで扱うクエリの値。
///
/// JSON では `null`・真偽値・整数・文字列と 1 対 1 に対応する。
/// `i64::MAX` 以下の整数は常に [`Int`](Self::Int) に正規化し、`i64::MAX` を超える 64 ビット符号なし整数だけ [`Uint`](Self::Uint) で持つ。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryValue {
    /// 値なし（Rust の `()`、JS の `undefined`、JSON の `null`）。
    Empty,
    Bool(bool),
    Int(i64),
    Uint(u64),
    String(Arc<str>),
}

impl QueryValue {
    /// `u64` を正規化した [`QueryValue`] にする。
    pub fn from_u64(n: u64) -> Self {
        match i64::try_from(n) {
            Ok(i) => Self::Int(i),
            Err(_) => Self::Uint(n),
        }
    }

    /// [`DiskValue`] を実装する値から [`QueryValue`] を作る。
    pub fn from_disk<V: DiskValue>(value: &V) -> Result<Self, Error> {
        let encoded = value.encode();
        let bytes = encoded.as_ref();
        let corrupt = || Error::from(QueryError::InvalidPlan(String::from("invalid disk value")));
        Ok(match V::value_type() {
            ValueType::Empty => Self::Empty,
            ValueType::Boolean => Self::Bool(*bytes.first().ok_or_else(corrupt)? != 0),
            ValueType::Uint8 => Self::Int(i64::from(*bytes.first().ok_or_else(corrupt)?)),
            ValueType::Uint16 => Self::Int(i64::from(u16::from_be_bytes(
                bytes.try_into().map_err(|_| corrupt())?,
            ))),
            ValueType::Uint32 => Self::Int(i64::from(u32::from_be_bytes(
                bytes.try_into().map_err(|_| corrupt())?,
            ))),
            ValueType::Uint64 => {
                Self::from_u64(u64::from_be_bytes(bytes.try_into().map_err(|_| corrupt())?))
            }
            ValueType::Int8 => Self::Int(i64::from(*bytes.first().ok_or_else(corrupt)? as i8)),
            ValueType::Int16 => Self::Int(i64::from(i16::from_be_bytes(
                bytes.try_into().map_err(|_| corrupt())?,
            ))),
            ValueType::Int32 => Self::Int(i64::from(i32::from_be_bytes(
                bytes.try_into().map_err(|_| corrupt())?,
            ))),
            ValueType::Int64 => {
                Self::Int(i64::from_be_bytes(bytes.try_into().map_err(|_| corrupt())?))
            }
            ValueType::String => {
                let s = core::str::from_utf8(bytes).map_err(|_| corrupt())?;
                Self::String(Arc::from(s))
            }
            ValueType::Enum(variants) => {
                let idx = usize::from(*bytes.first().ok_or_else(corrupt)?);
                let name = variants.get(idx).ok_or_else(corrupt)?;
                Self::String(Arc::from(name.as_str()))
            }
        })
    }

    /// [`QueryValue`] を [`DiskValue`] 型 `V` へ戻す。型や範囲が合わなければエラーを返す。
    pub fn to_disk<V: DiskValue>(&self) -> Result<V, Error> {
        let mismatch = || Error::from(QueryError::TypeMismatch("query value does not match type"));
        match V::value_type() {
            ValueType::Empty => match self {
                Self::Empty => V::decode(&[]).map_err(Into::into),
                _ => Err(mismatch()),
            },
            ValueType::Boolean => match self {
                Self::Bool(b) => V::decode(&[u8::from(*b)]).map_err(Into::into),
                _ => Err(mismatch()),
            },
            ValueType::Uint8 => {
                let v =
                    u8::try_from(self.as_u64().ok_or_else(mismatch)?).map_err(|_| mismatch())?;
                V::decode(&v.to_be_bytes()).map_err(Into::into)
            }
            ValueType::Uint16 => {
                let v =
                    u16::try_from(self.as_u64().ok_or_else(mismatch)?).map_err(|_| mismatch())?;
                V::decode(&v.to_be_bytes()).map_err(Into::into)
            }
            ValueType::Uint32 => {
                let v =
                    u32::try_from(self.as_u64().ok_or_else(mismatch)?).map_err(|_| mismatch())?;
                V::decode(&v.to_be_bytes()).map_err(Into::into)
            }
            ValueType::Uint64 => {
                let v = self.as_u64().ok_or_else(mismatch)?;
                V::decode(&v.to_be_bytes()).map_err(Into::into)
            }
            ValueType::Int8 => {
                let v =
                    i8::try_from(self.as_i64().ok_or_else(mismatch)?).map_err(|_| mismatch())?;
                V::decode(&v.to_be_bytes()).map_err(Into::into)
            }
            ValueType::Int16 => {
                let v =
                    i16::try_from(self.as_i64().ok_or_else(mismatch)?).map_err(|_| mismatch())?;
                V::decode(&v.to_be_bytes()).map_err(Into::into)
            }
            ValueType::Int32 => {
                let v =
                    i32::try_from(self.as_i64().ok_or_else(mismatch)?).map_err(|_| mismatch())?;
                V::decode(&v.to_be_bytes()).map_err(Into::into)
            }
            ValueType::Int64 => {
                let v = self.as_i64().ok_or_else(mismatch)?;
                V::decode(&v.to_be_bytes()).map_err(Into::into)
            }
            ValueType::String => match self {
                Self::String(s) => V::decode(s.as_bytes()).map_err(Into::into),
                _ => Err(mismatch()),
            },
            ValueType::Enum(variants) => match self {
                Self::String(s) => {
                    let idx = variants
                        .iter()
                        .position(|name| name == s.as_ref())
                        .and_then(|i| u8::try_from(i).ok())
                        .ok_or_else(mismatch)?;
                    V::decode(&[idx]).map_err(Into::into)
                }
                _ => Err(mismatch()),
            },
        }
    }

    fn as_i64(&self) -> Option<i64> {
        match *self {
            Self::Int(n) => Some(n),
            _ => None,
        }
    }

    fn as_u64(&self) -> Option<u64> {
        match *self {
            Self::Int(n) => u64::try_from(n).ok(),
            Self::Uint(n) => Some(n),
            _ => None,
        }
    }

    fn matches_type(&self, vt: &ValueType) -> bool {
        match vt {
            ValueType::Empty => matches!(self, Self::Empty),
            ValueType::Boolean => matches!(self, Self::Bool(_)),
            ValueType::Uint8 => self.as_u64().and_then(|n| u8::try_from(n).ok()).is_some(),
            ValueType::Uint16 => self.as_u64().and_then(|n| u16::try_from(n).ok()).is_some(),
            ValueType::Uint32 => self.as_u64().and_then(|n| u32::try_from(n).ok()).is_some(),
            ValueType::Uint64 => self.as_u64().is_some(),
            ValueType::Int8 => self.as_i64().and_then(|n| i8::try_from(n).ok()).is_some(),
            ValueType::Int16 => self.as_i64().and_then(|n| i16::try_from(n).ok()).is_some(),
            ValueType::Int32 => self.as_i64().and_then(|n| i32::try_from(n).ok()).is_some(),
            ValueType::Int64 => self.as_i64().is_some(),
            ValueType::String => matches!(self, Self::String(_)),
            ValueType::Enum(variants) => matches!(
                self,
                Self::String(s) if variants.iter().any(|name| name == s.as_ref())
            ),
        }
    }
}

impl Serialize for QueryValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Empty => serializer.serialize_unit(),
            Self::Bool(b) => serializer.serialize_bool(*b),
            Self::Int(n) => serializer.serialize_i64(*n),
            Self::Uint(n) => serializer.serialize_u64(*n),
            Self::String(s) => serializer.serialize_str(s),
        }
    }
}

impl<'de> Deserialize<'de> for QueryValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        impl<'de> de::Visitor<'de> for Visitor {
            type Value = QueryValue;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("null, a boolean, a 64-bit integer, or a string")
            }

            fn visit_unit<E: de::Error>(self) -> Result<QueryValue, E> {
                Ok(QueryValue::Empty)
            }

            fn visit_none<E: de::Error>(self) -> Result<QueryValue, E> {
                Ok(QueryValue::Empty)
            }

            fn visit_bool<E: de::Error>(self, v: bool) -> Result<QueryValue, E> {
                Ok(QueryValue::Bool(v))
            }

            fn visit_i64<E: de::Error>(self, v: i64) -> Result<QueryValue, E> {
                Ok(QueryValue::Int(v))
            }

            fn visit_u64<E: de::Error>(self, v: u64) -> Result<QueryValue, E> {
                Ok(QueryValue::from_u64(v))
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<QueryValue, E> {
                Ok(QueryValue::String(Arc::from(v)))
            }

            fn visit_string<E: de::Error>(self, v: String) -> Result<QueryValue, E> {
                Ok(QueryValue::String(Arc::from(v)))
            }
        }

        deserializer.deserialize_any(Visitor)
    }
}

/// [`MergePolicy`] の内部種別（非公開モジュール内の `pub` 型として外部からは参照不可にする）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PolicyKind {
    Overwrite,
    KeepExisting,
    Sum,
    Max,
    Min,
    Average,
    SaturatingSub,
}

impl PolicyKind {
    fn is_numeric(self) -> bool {
        !matches!(self, Self::Overwrite | Self::KeepExisting)
    }
}

fn is_integer_type(vt: &ValueType) -> bool {
    matches!(
        vt,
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

fn supports_average(vt: &ValueType) -> bool {
    matches!(
        vt,
        ValueType::Uint16
            | ValueType::Uint32
            | ValueType::Uint64
            | ValueType::Int32
            | ValueType::Int64
    )
}

#[derive(Serialize, Deserialize)]
struct VersionedPlan<'a> {
    version: u32,
    query: Cow<'a, PlanNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub(crate) enum PlanNode {
    Input {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none", rename = "valueType")]
        value_type: Option<ValueType>,
    },
    ShiftF {
        z: u8,
        index: i32,
        input: Box<PlanNode>,
    },
    ShiftX {
        z: u8,
        index: i32,
        input: Box<PlanNode>,
    },
    ShiftY {
        z: u8,
        index: i32,
        input: Box<PlanNode>,
    },
    ZoomOutFxy {
        z: u8,
        policy: PolicyKind,
        input: Box<PlanNode>,
    },
    ExtrudeF {
        z: u8,
        start: i32,
        end: i32,
        policy: PolicyKind,
        input: Box<PlanNode>,
    },
    ExtrudeX {
        z: u8,
        start: u32,
        end: u32,
        policy: PolicyKind,
        input: Box<PlanNode>,
    },
    ExtrudeY {
        z: u8,
        start: u32,
        end: u32,
        policy: PolicyKind,
        input: Box<PlanNode>,
    },
    FalloffF {
        z: u8,
        radius: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<Side>,
        #[serde(default)]
        pattern: FalloffPattern,
        policy: PolicyKind,
        input: Box<PlanNode>,
    },
    FalloffX {
        z: u8,
        radius: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<Side>,
        #[serde(default)]
        pattern: FalloffPattern,
        policy: PolicyKind,
        input: Box<PlanNode>,
    },
    FalloffY {
        z: u8,
        radius: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<Side>,
        #[serde(default)]
        pattern: FalloffPattern,
        policy: PolicyKind,
        input: Box<PlanNode>,
    },
    RemapOr {
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "outputType"
        )]
        output_type: Option<ValueType>,
        table: Vec<(QueryValue, QueryValue)>,
        default: QueryValue,
        input: Box<PlanNode>,
    },
    Merge {
        policy: PolicyKind,
        lhs: Box<PlanNode>,
        rhs: Box<PlanNode>,
    },
}

/// `PolicyKind` を `MergePolicy` 具体型に展開する。各アームは `Query<V, M>` を返し、`Ok(..)` で包まれる。
macro_rules! with_policy_avg {
    ($policy:expr, $p:ident => $body:expr) => {
        Ok(match $policy {
            PolicyKind::Overwrite => {
                let $p = Overwrite;
                $body
            }
            PolicyKind::KeepExisting => {
                let $p = KeepExisting;
                $body
            }
            PolicyKind::Sum => {
                let $p = Sum;
                $body
            }
            PolicyKind::Max => {
                let $p = Max;
                $body
            }
            PolicyKind::Min => {
                let $p = Min;
                $body
            }
            PolicyKind::Average => {
                let $p = Average;
                $body
            }
            PolicyKind::SaturatingSub => {
                let $p = SaturatingSub;
                $body
            }
        })
    };
}

/// `Average` を実装しない整数型向け。Average のアームだけ `TypeMismatch` を返す。
macro_rules! with_policy_no_avg {
    ($policy:expr, $p:ident => $body:expr) => {
        match $policy {
            PolicyKind::Overwrite => {
                let $p = Overwrite;
                Ok($body)
            }
            PolicyKind::KeepExisting => {
                let $p = KeepExisting;
                Ok($body)
            }
            PolicyKind::Sum => {
                let $p = Sum;
                Ok($body)
            }
            PolicyKind::Max => {
                let $p = Max;
                Ok($body)
            }
            PolicyKind::Min => {
                let $p = Min;
                Ok($body)
            }
            PolicyKind::Average => Err(QueryError::TypeMismatch(
                "average is not supported for this integer type",
            )
            .into()),
            PolicyKind::SaturatingSub => {
                let $p = SaturatingSub;
                Ok($body)
            }
        }
    };
}

/// `compile_int` が扱う整数型。`Average` 対応の有無を型レベルで分岐する。
trait PlanInt:
    SafeValue
    + DiskValue
    + Ord
    + Default
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + TryFrom<u64>
    + 'static
{
    fn apply_zoom_out<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        policy: PolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_extrude_f<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        start: i32,
        end: i32,
        policy: PolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_extrude_x<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        start: u32,
        end: u32,
        policy: PolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_extrude_y<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        start: u32,
        end: u32,
        policy: PolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_falloff_f<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        policy: PolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_falloff_x<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        policy: PolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_falloff_y<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        policy: PolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_merge<M>(
        lhs: Query<Self, M>,
        rhs: Query<Self, M>,
        policy: PolicyKind,
    ) -> Result<Query<Self, M>, Error>
    where
        M: ReadMode<Join<M> = M>;
}

macro_rules! impl_plan_int {
    ($with:ident: $($t:ty),*) => {$(
        impl PlanInt for $t {
            fn apply_zoom_out<M: ReadMode>(
                q: Query<Self, M>, z: u8, policy: PolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.zoom_out_fxy(z, p))
            }

            fn apply_extrude_f<M: ReadMode>(
                q: Query<Self, M>, z: u8, start: i32, end: i32, policy: PolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.extrude_f(z, start, end, p))
            }

            fn apply_extrude_x<M: ReadMode>(
                q: Query<Self, M>, z: u8, start: u32, end: u32, policy: PolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.extrude_x(z, start, end, p))
            }

            fn apply_extrude_y<M: ReadMode>(
                q: Query<Self, M>, z: u8, start: u32, end: u32, policy: PolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.extrude_y(z, start, end, p))
            }

            fn apply_falloff_f<M: ReadMode>(
                q: Query<Self, M>, z: u8, radius: u32,
                direction: Option<Side>, pattern: FalloffPattern, policy: PolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.falloff_f(z, radius, direction, pattern, p))
            }

            fn apply_falloff_x<M: ReadMode>(
                q: Query<Self, M>, z: u8, radius: u32,
                direction: Option<Side>, pattern: FalloffPattern, policy: PolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.falloff_x(z, radius, direction, pattern, p))
            }

            fn apply_falloff_y<M: ReadMode>(
                q: Query<Self, M>, z: u8, radius: u32,
                direction: Option<Side>, pattern: FalloffPattern, policy: PolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.falloff_y(z, radius, direction, pattern, p))
            }

            fn apply_merge<M>(
                lhs: Query<Self, M>, rhs: Query<Self, M>, policy: PolicyKind,
            ) -> Result<Query<Self, M>, Error>
            where
                M: ReadMode<Join<M> = M>,
            {
                $with!(policy, p => lhs.merge(rhs, p))
            }
        }
    )*};
}

impl_plan_int!(with_policy_avg: u16, u32, u64, i32, i64);
impl_plan_int!(with_policy_no_avg: u8, i8, i16);

/// 値型の相互変換を 1 要素ずつ適用する単項演算。`QueryValue` と `DiskValue` の境界を跨ぐために使う。
struct Convert<In, Out>
where
    In: SafeValue + 'static,
    Out: SafeValue + 'static,
{
    convert: fn(&In) -> Result<Out, Error>,
}

impl<In: SafeValue + 'static, Out: SafeValue + 'static> Convert<In, Out> {
    fn new(convert: fn(&In) -> Result<Out, Error>) -> Self {
        Self { convert }
    }
}

impl<In: SafeValue + 'static, Out: SafeValue + 'static> UnaryOperator<In, Out>
    for Convert<In, Out>
{
    fn validate(&self) -> Result<(), Error> {
        Ok(())
    }

    fn run<'a>(&'a self, input: QueryIter<'a, In>) -> Result<QueryIter<'a, Out>, Error> {
        let convert = self.convert;
        Ok(QueryIter::new(input.map(move |item| {
            item.and_then(|(id, v)| convert(&v).map(|o| (id, o)))
        })))
    }

    fn reverse_target(&self, output_target: RangeId, out: &mut Vec<RangeId>) {
        out.push(output_target);
    }

    fn input_bounds(&self, bounds: Vec<RangeId>) -> Vec<RangeId> {
        bounds
    }
}

macro_rules! dispatch_int_type {
    ($vt:expr, $T:ident => $body:expr) => {
        match $vt {
            ValueType::Uint8 => {
                type $T = u8;
                $body
            }
            ValueType::Uint16 => {
                type $T = u16;
                $body
            }
            ValueType::Uint32 => {
                type $T = u32;
                $body
            }
            ValueType::Uint64 => {
                type $T = u64;
                $body
            }
            ValueType::Int8 => {
                type $T = i8;
                $body
            }
            ValueType::Int16 => {
                type $T = i16;
                $body
            }
            ValueType::Int32 => {
                type $T = i32;
                $body
            }
            ValueType::Int64 => {
                type $T = i64;
                $body
            }
            _ => {
                return Err(
                    QueryError::TypeMismatch("a numeric query value must be an integer").into(),
                );
            }
        }
    };
}

macro_rules! dispatch_any_policy {
    ($policy:expr, $p:ident => $body:expr) => {
        match $policy {
            PolicyKind::Overwrite => {
                let $p = Overwrite;
                $body
            }
            PolicyKind::KeepExisting => {
                let $p = KeepExisting;
                $body
            }
            _ => unreachable!("numeric policy is compiled via compile_int"),
        }
    };
}

impl PlanNode {
    pub(crate) fn validate_types(&self) -> Result<(), Error> {
        self.inputs()?;
        self.output_type()?;
        Ok(())
    }

    /// バージョン付き JSON 文字列から [`PlanNode`] を復元し、型整合性を検証する。
    pub(crate) fn from_json(json: &str) -> Result<Self, Error> {
        let env: VersionedPlan<'_> =
            serde_json::from_str(json).map_err(|e| QueryError::InvalidPlan(format!("{e}")))?;
        if env.version != PLAN_VERSION {
            return Err(QueryError::InvalidPlan(format!(
                "unsupported query plan version: {}",
                env.version
            ))
            .into());
        }
        let node = env.query.into_owned();
        node.validate_types()?;
        Ok(node)
    }

    /// [`PlanNode`] をバージョン付き JSON 文字列へ変換する。型情報が欠けていたり不整合があればエラーを返す。
    pub(crate) fn to_json(&self) -> Result<String, Error> {
        self.validate_types()?;
        serde_json::to_string(&VersionedPlan {
            version: PLAN_VERSION,
            query: Cow::Borrowed(self),
        })
        .map_err(|e| QueryError::InvalidPlan(format!("{e}")).into())
    }

    /// Wasm 内部ブリッジ用。バージョンや型情報の省略を許して生の [`PlanNode`] を読み込む。
    pub(crate) fn from_raw_json(json: &str) -> Result<Self, Error> {
        serde_json::from_str(json).map_err(|e| QueryError::InvalidPlan(format!("{e}")).into())
    }

    /// Wasm 内部ブリッジ用。生の [`PlanNode`] を JSON 文字列へ書き出す。
    pub(crate) fn to_raw_json(&self) -> Result<String, Error> {
        serde_json::to_string(self).map_err(|e| QueryError::InvalidPlan(format!("{e}")).into())
    }

    /// この計画が必要とする入力名と [`ValueType`] の対応を返す。
    pub(crate) fn inputs(&self) -> Result<BTreeMap<String, ValueType>, Error> {
        let mut out = BTreeMap::new();
        self.collect_inputs(&mut out)?;
        Ok(out)
    }

    fn collect_inputs(&self, out: &mut BTreeMap<String, ValueType>) -> Result<(), Error> {
        match self {
            Self::Input { name, value_type } => {
                let Some(vt) = value_type else {
                    return Err(QueryError::InvalidPlan(format!(
                        "input '{name}' is missing valueType"
                    ))
                    .into());
                };
                if let Some(prev) = out.get(name.as_str()) {
                    if prev != vt {
                        return Err(QueryError::InvalidPlan(format!(
                            "input '{name}' has conflicting value types: {prev} vs {vt}"
                        ))
                        .into());
                    }
                } else {
                    out.insert(name.clone(), vt.clone());
                }
                Ok(())
            }
            Self::ShiftF { input, .. }
            | Self::ShiftX { input, .. }
            | Self::ShiftY { input, .. }
            | Self::ZoomOutFxy { input, .. }
            | Self::ExtrudeF { input, .. }
            | Self::ExtrudeX { input, .. }
            | Self::ExtrudeY { input, .. }
            | Self::FalloffF { input, .. }
            | Self::FalloffX { input, .. }
            | Self::FalloffY { input, .. }
            | Self::RemapOr { input, .. } => input.collect_inputs(out),
            Self::Merge { lhs, rhs, .. } => {
                lhs.collect_inputs(out)?;
                rhs.collect_inputs(out)
            }
        }
    }

    /// 木全体の型整合性を検証し、出力の [`ValueType`] を返す。
    pub fn output_type(&self) -> Result<ValueType, Error> {
        match self {
            Self::Input { name, value_type } => value_type.clone().ok_or_else(|| {
                QueryError::InvalidPlan(format!("input '{name}' is missing valueType")).into()
            }),
            Self::ShiftF { input, .. }
            | Self::ShiftX { input, .. }
            | Self::ShiftY { input, .. } => input.output_type(),
            Self::ZoomOutFxy { policy, input, .. }
            | Self::ExtrudeF { policy, input, .. }
            | Self::ExtrudeX { policy, input, .. }
            | Self::ExtrudeY { policy, input, .. } => {
                let vt = input.output_type()?;
                check_policy_type(*policy, &vt)?;
                Ok(vt)
            }
            Self::FalloffF { policy, input, .. }
            | Self::FalloffX { policy, input, .. }
            | Self::FalloffY { policy, input, .. } => {
                let vt = input.output_type()?;
                if !is_integer_type(&vt) {
                    return Err(
                        QueryError::TypeMismatch("falloff requires an integer value type").into(),
                    );
                }
                check_policy_type(*policy, &vt)?;
                Ok(vt)
            }
            Self::RemapOr {
                output_type,
                table,
                default,
                input,
            } => {
                let in_vt = input.output_type()?;
                let out_vt = output_type.clone().ok_or_else(|| {
                    QueryError::InvalidPlan(String::from("remapOr is missing outputType"))
                })?;
                for (k, v) in table {
                    if !k.matches_type(&in_vt) {
                        return Err(QueryError::TypeMismatch(
                            "remapOr table key does not match input valueType",
                        )
                        .into());
                    }
                    if !v.matches_type(&out_vt) {
                        return Err(QueryError::TypeMismatch(
                            "remapOr table value does not match outputType",
                        )
                        .into());
                    }
                }
                if !default.matches_type(&out_vt) {
                    return Err(QueryError::TypeMismatch(
                        "remapOr default value does not match outputType",
                    )
                    .into());
                }
                Ok(out_vt)
            }
            Self::Merge { policy, lhs, rhs } => {
                let l = lhs.output_type()?;
                let r = rhs.output_type()?;
                if l != r {
                    return Err(QueryError::TypeMismatch(
                        "merge inputs must have the same valueType",
                    )
                    .into());
                }
                check_policy_type(*policy, &l)?;
                Ok(l)
            }
        }
    }

    /// 内部コンパイル用：型情報があるときはその [`ValueType`] を返す（匿名クエリでは `None`）。
    fn inferred_type(&self) -> Option<ValueType> {
        match self {
            Self::Input { value_type, .. } => value_type.clone(),
            Self::ShiftF { input, .. }
            | Self::ShiftX { input, .. }
            | Self::ShiftY { input, .. }
            | Self::ZoomOutFxy { input, .. }
            | Self::ExtrudeF { input, .. }
            | Self::ExtrudeX { input, .. }
            | Self::ExtrudeY { input, .. }
            | Self::FalloffF { input, .. }
            | Self::FalloffX { input, .. }
            | Self::FalloffY { input, .. } => input.inferred_type(),
            Self::RemapOr { output_type, .. } => output_type.clone(),
            Self::Merge { lhs, rhs, .. } => lhs.inferred_type().or_else(|| rhs.inferred_type()),
        }
    }

    fn compile_numeric_root<M>(
        &self,
        resolve: &impl Fn(&str) -> Result<Query<QueryValue, M>, Error>,
    ) -> Result<Query<QueryValue, M>, Error>
    where
        M: ReadMode<Join<M> = M>,
    {
        let vt = self.inferred_type().unwrap_or(ValueType::Int64);
        dispatch_int_type!(vt, T => Ok(
            self.compile_int::<T, M>(resolve)?
                .wrap_unary(Convert::<T, QueryValue>::new(QueryValue::from_disk))
        ))
    }

    fn compile_value<M>(
        &self,
        resolve: &impl Fn(&str) -> Result<Query<QueryValue, M>, Error>,
    ) -> Result<Query<QueryValue, M>, Error>
    where
        M: ReadMode<Join<M> = M>,
    {
        match self {
            Self::Input { name, .. } => resolve(name),
            Self::ShiftF { z, index, input } => {
                Ok(input.compile_value(resolve)?.shift_f(*z, *index))
            }
            Self::ShiftX { z, index, input } => {
                Ok(input.compile_value(resolve)?.shift_x(*z, *index))
            }
            Self::ShiftY { z, index, input } => {
                Ok(input.compile_value(resolve)?.shift_y(*z, *index))
            }
            Self::ZoomOutFxy { z, policy, input } => {
                if policy.is_numeric() {
                    self.compile_numeric_root(resolve)
                } else {
                    let q = input.compile_value(resolve)?;
                    Ok(dispatch_any_policy!(*policy, p => q.zoom_out_fxy(*z, p)))
                }
            }
            Self::ExtrudeF {
                z,
                start,
                end,
                policy,
                input,
            } => {
                if policy.is_numeric() {
                    self.compile_numeric_root(resolve)
                } else {
                    let q = input.compile_value(resolve)?;
                    Ok(dispatch_any_policy!(*policy, p => q.extrude_f(*z, *start, *end, p)))
                }
            }
            Self::ExtrudeX {
                z,
                start,
                end,
                policy,
                input,
            } => {
                if policy.is_numeric() {
                    self.compile_numeric_root(resolve)
                } else {
                    let q = input.compile_value(resolve)?;
                    Ok(dispatch_any_policy!(*policy, p => q.extrude_x(*z, *start, *end, p)))
                }
            }
            Self::ExtrudeY {
                z,
                start,
                end,
                policy,
                input,
            } => {
                if policy.is_numeric() {
                    self.compile_numeric_root(resolve)
                } else {
                    let q = input.compile_value(resolve)?;
                    Ok(dispatch_any_policy!(*policy, p => q.extrude_y(*z, *start, *end, p)))
                }
            }
            Self::FalloffF { .. } | Self::FalloffX { .. } | Self::FalloffY { .. } => {
                self.compile_numeric_root(resolve)
            }
            Self::RemapOr {
                table,
                default,
                input,
                ..
            } => Ok(input.compile_value(resolve)?.wrap_unary(
                crate::query::ops::unary::remap::Remap::new(
                    table.iter().cloned().collect(),
                    default.clone(),
                ),
            )),
            Self::Merge { policy, lhs, rhs } => {
                if policy.is_numeric() {
                    self.compile_numeric_root(resolve)
                } else {
                    let l = lhs.compile_value(resolve)?;
                    let r = rhs.compile_value(resolve)?;
                    Ok(dispatch_any_policy!(*policy, p => l.merge(r, p)))
                }
            }
        }
    }

    fn compile_int<T, M>(
        &self,
        resolve: &impl Fn(&str) -> Result<Query<QueryValue, M>, Error>,
    ) -> Result<Query<T, M>, Error>
    where
        T: PlanInt,
        M: ReadMode<Join<M> = M>,
    {
        match self {
            Self::Input { .. } | Self::RemapOr { .. } => Ok(self
                .compile_value(resolve)?
                .wrap_unary(Convert::<QueryValue, T>::new(QueryValue::to_disk::<T>))),
            Self::ShiftF { z, index, input } => {
                Ok(input.compile_int::<T, M>(resolve)?.shift_f(*z, *index))
            }
            Self::ShiftX { z, index, input } => {
                Ok(input.compile_int::<T, M>(resolve)?.shift_x(*z, *index))
            }
            Self::ShiftY { z, index, input } => {
                Ok(input.compile_int::<T, M>(resolve)?.shift_y(*z, *index))
            }
            Self::ZoomOutFxy { z, policy, input } => {
                let q = input.compile_int::<T, M>(resolve)?;
                T::apply_zoom_out(q, *z, *policy)
            }
            Self::ExtrudeF {
                z,
                start,
                end,
                policy,
                input,
            } => {
                let q = input.compile_int::<T, M>(resolve)?;
                T::apply_extrude_f(q, *z, *start, *end, *policy)
            }
            Self::ExtrudeX {
                z,
                start,
                end,
                policy,
                input,
            } => {
                let q = input.compile_int::<T, M>(resolve)?;
                T::apply_extrude_x(q, *z, *start, *end, *policy)
            }
            Self::ExtrudeY {
                z,
                start,
                end,
                policy,
                input,
            } => {
                let q = input.compile_int::<T, M>(resolve)?;
                T::apply_extrude_y(q, *z, *start, *end, *policy)
            }
            Self::FalloffF {
                z,
                radius,
                direction,
                pattern,
                policy,
                input,
            } => {
                let q = input.compile_int::<T, M>(resolve)?;
                T::apply_falloff_f(q, *z, *radius, *direction, *pattern, *policy)
            }
            Self::FalloffX {
                z,
                radius,
                direction,
                pattern,
                policy,
                input,
            } => {
                let q = input.compile_int::<T, M>(resolve)?;
                T::apply_falloff_x(q, *z, *radius, *direction, *pattern, *policy)
            }
            Self::FalloffY {
                z,
                radius,
                direction,
                pattern,
                policy,
                input,
            } => {
                let q = input.compile_int::<T, M>(resolve)?;
                T::apply_falloff_y(q, *z, *radius, *direction, *pattern, *policy)
            }
            Self::Merge { policy, lhs, rhs } => {
                let l = lhs.compile_int::<T, M>(resolve)?;
                let r = rhs.compile_int::<T, M>(resolve)?;
                T::apply_merge(l, r, *policy)
            }
        }
    }
}

fn check_policy_type(policy: PolicyKind, vt: &ValueType) -> Result<(), Error> {
    if !policy.is_numeric() {
        return Ok(());
    }
    if !is_integer_type(vt) {
        return Err(QueryError::TypeMismatch(
            "numeric merge policy requires an integer value type",
        )
        .into());
    }
    if policy == PolicyKind::Average && !supports_average(vt) {
        return Err(
            QueryError::TypeMismatch("average is not supported for this integer type").into(),
        );
    }
    Ok(())
}

enum BoundInput {
    Sync(Query<QueryValue, ReadSync>, ValueType),
    Async(Query<QueryValue, ReadAsync>, ValueType),
}

impl BoundInput {
    fn value_type(&self) -> &ValueType {
        match self {
            Self::Sync(_, vt) | Self::Async(_, vt) => vt,
        }
    }
}

/// 未バインドの [`Query`] の各入力名へ入力源を結びつけて、評価可能な [`Query`] を構築するビルダー。
pub struct QueryBinder {
    plan: Result<PlanNode, Error>,
    inputs: HashMap<String, BoundInput>,
}

impl QueryBinder {
    fn from_result(plan: Result<PlanNode, Error>) -> Self {
        Self {
            plan,
            inputs: HashMap::new(),
        }
    }

    /// 同期入力源 `source` を名前 `name` に結びつける。
    pub fn bind<S>(mut self, name: impl Into<String>, source: S) -> Self
    where
        S: SyncSource + 'static,
        S::Value: DiskValue,
    {
        let vt = S::Value::value_type();
        let q = source
            .query()
            .wrap_unary(Convert::<S::Value, QueryValue>::new(QueryValue::from_disk));
        self.inputs.insert(name.into(), BoundInput::Sync(q, vt));
        self
    }

    /// 非同期入力源 `source` を名前 `name` に結びつける。
    pub fn bind_async<S>(mut self, name: impl Into<String>, source: S) -> Self
    where
        S: Source<Mode = ReadAsync> + 'static,
        S::Value: DiskValue,
    {
        let vt = S::Value::value_type();
        let q = source
            .query()
            .wrap_unary(Convert::<S::Value, QueryValue>::new(QueryValue::from_disk));
        self.inputs.insert(name.into(), BoundInput::Async(q, vt));
        self
    }

    fn validate_bindings<W: DiskValue>(
        inputs: &HashMap<String, BoundInput>,
        plan: &PlanNode,
    ) -> Result<(), Error> {
        let required = plan.inputs()?;
        let output = plan.output_type()?;
        if output != W::value_type() {
            return Err(QueryError::TypeMismatch(
                "requested output type does not match query plan outputType",
            )
            .into());
        }
        for (name, expected_vt) in &required {
            let Some(bound) = inputs.get(name.as_str()) else {
                return Err(QueryError::InvalidPlan(format!("unbound input: {name}")).into());
            };
            if bound.value_type() != expected_vt {
                return Err(QueryError::TypeMismatch(
                    "bound source value type does not match query plan",
                )
                .into());
            }
        }
        for name in inputs.keys() {
            if !required.contains_key(name.as_str()) {
                return Err(QueryError::InvalidPlan(format!("unused input: {name}")).into());
            }
        }
        Ok(())
    }

    /// 同期入力源だけで構成された [`Query<W, ReadSync>`] を構築する。
    pub fn build<W: DiskValue + SafeValue + 'static>(self) -> Result<Query<W, ReadSync>, Error> {
        let Self { plan, inputs } = self;
        let plan = plan?;
        Self::validate_bindings::<W>(&inputs, &plan)?;
        let q = plan.compile_value::<ReadSync>(&|name| match inputs.get(name) {
            Some(BoundInput::Sync(q, _)) => Ok(q.clone()),
            Some(BoundInput::Async(..)) => Err(QueryError::InvalidParameter(
                "async source cannot be built as ReadSync; use build_async",
            )
            .into()),
            None => Err(QueryError::InvalidPlan(format!("unbound input: {name}")).into()),
        })?;
        Ok(q.wrap_unary(Convert::<QueryValue, W>::new(QueryValue::to_disk::<W>)))
    }

    /// 非同期入力源を含む [`Query<W, ReadAsync>`] を構築する。同期入力源もそのまま混ぜられる。
    pub fn build_async<W: DiskValue + SafeValue + 'static>(
        self,
    ) -> Result<Query<W, ReadAsync>, Error> {
        let Self { plan, inputs } = self;
        let plan = plan?;
        Self::validate_bindings::<W>(&inputs, &plan)?;
        let q = plan.compile_value::<ReadAsync>(&|name| match inputs.get(name) {
            Some(BoundInput::Sync(q, _)) => Ok(q.clone().into_async()),
            Some(BoundInput::Async(q, _)) => Ok(q.clone()),
            None => Err(QueryError::InvalidPlan(format!("unbound input: {name}")).into()),
        })?;
        Ok(q.wrap_unary(Convert::<QueryValue, W>::new(QueryValue::to_disk::<W>)))
    }
}

impl<V: SafeValue + 'static> Query<V, Template> {
    /// このクエリが必要とする入力名と値型の対応を返す。
    pub fn inputs(&self) -> Result<BTreeMap<String, ValueType>, Error> {
        let node = self.0.to_plan_node().ok_or_else(|| {
            Error::from(QueryError::InvalidPlan(String::from(
                "query is not serializable",
            )))
        })?;
        node.inputs()
    }

    /// 未バインドの [`Query`] に同期入力源 `source` を結びつけた [`QueryBinder`] を作る。
    pub fn bind<S>(self, name: impl Into<String>, source: S) -> QueryBinder
    where
        S: SyncSource + 'static,
        S::Value: DiskValue,
    {
        QueryBinder::from_result(self.to_plan_node()).bind(name, source)
    }

    /// 未バインドの [`Query`] に非同期入力源 `source` を結びつけた [`QueryBinder`] を作る。
    pub fn bind_async<S>(self, name: impl Into<String>, source: S) -> QueryBinder
    where
        S: Source<Mode = ReadAsync> + 'static,
        S::Value: DiskValue,
    {
        QueryBinder::from_result(self.to_plan_node()).bind_async(name, source)
    }
}

impl Query<QueryValue, Template> {
    /// Wasm 内部ブリッジ用。生の [`PlanNode`] JSON を読み込む（バージョンや型情報の省略を許す）。
    #[doc(hidden)]
    pub fn __from_raw_json(json: &str) -> Result<Self, Error> {
        Ok(Query::new(QueryNode::Template(PlanNode::from_raw_json(
            json,
        )?)))
    }

    /// Wasm 内部ブリッジ用。バージョン付き JSON を型検証込みで読み込む。出力型は問わない。
    #[doc(hidden)]
    pub fn __from_json(json: &str) -> Result<Self, Error> {
        Ok(Query::new(QueryNode::Template(PlanNode::from_json(json)?)))
    }

    /// Wasm 内部ブリッジ用。生の [`PlanNode`] を JSON 文字列へ書き出す。
    #[doc(hidden)]
    pub fn __to_raw_json(&self) -> Result<String, Error> {
        let node = self.0.to_plan_node().ok_or_else(|| {
            Error::from(QueryError::InvalidPlan(String::from(
                "query is not serializable",
            )))
        })?;
        node.to_raw_json()
    }

    /// Wasm 内部ブリッジ用。各入力名を `resolve` で [`Query`] へ解決し、評価可能な [`Query`] を組み立てる。
    #[doc(hidden)]
    pub fn compile<M>(
        &self,
        resolve: &impl Fn(&str) -> Result<Query<QueryValue, M>, Error>,
    ) -> Result<Query<QueryValue, M>, Error>
    where
        M: ReadMode<Join<M> = M>,
    {
        let node = self.0.to_plan_node().ok_or_else(|| {
            Error::from(QueryError::InvalidPlan(String::from(
                "query is not serializable",
            )))
        })?;
        node.compile_value(resolve)
    }
}
