//! クエリの演算の木を、入力源から切り離したデータとして扱う。
//!
//! [`QueryPlan`] は入力を名前と値の型だけで持つので、JSON に保存したり、木を辿って表示したりできる。
//! 評価するときは [`QueryPlan::bind`] で入力源を結びつけ、[`QueryBinder::build`] で [`Query`] にする。

#[cfg(test)]
mod test;

use crate::collection::{DiskValue, ValueType};
use crate::query::QueryNode;
use crate::query::merge_policy::{Average, KeepExisting, Max, Min, Overwrite, SaturatingSub, Sum};
use crate::query::{
    FalloffPattern, Query, QueryError, QueryIter, ReadAsync, ReadMode, ReadSync, SafeValue, Source,
    SyncSource, UnaryOperator,
};
use crate::{Error, RangeId, Side};
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use core::marker::PhantomData;
use core::ops::{Add, Div, Mul, Rem, Sub};
use hashbrown::HashMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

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

/// `i64` に収まる値は [`Int`](QueryValue::Int) に、収まらない値だけを [`Uint`](QueryValue::Uint) にする。
impl From<u64> for QueryValue {
    fn from(n: u64) -> Self {
        match i64::try_from(n) {
            Ok(i) => Self::Int(i),
            Err(_) => Self::Uint(n),
        }
    }
}

impl QueryValue {
    /// [`DiskValue`] を実装する値から [`QueryValue`] を作る。
    pub fn from_disk<V: DiskValue>(value: &V) -> Self {
        value.to_query_value()
    }

    /// [`QueryValue`] を [`DiskValue`] 型 `V` へ戻す。型や範囲が合わなければエラーを返す。
    pub fn to_disk<V: DiskValue>(&self) -> Result<V, Error> {
        V::from_query_value(self)
            .ok_or_else(|| QueryError::TypeMismatch("query value does not match type").into())
    }

    pub(crate) fn as_i64(&self) -> Option<i64> {
        match *self {
            Self::Int(n) => Some(n),
            _ => None,
        }
    }

    pub(crate) fn as_u64(&self) -> Option<u64> {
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
                Ok(QueryValue::from(v))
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

/// [`MergePolicy`](crate::query::merge_policy::MergePolicy) の種類を表す列挙型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum MergePolicyKind {
    Overwrite,
    KeepExisting,
    Sum,
    Max,
    Min,
    Average,
    SaturatingSub,
}

impl MergePolicyKind {
    fn is_numeric(self) -> bool {
        !matches!(self, Self::Overwrite | Self::KeepExisting)
    }

    /// 値の型が `vt` の値をこの規則でまとめられるかを確かめる。
    fn check_type(self, vt: &ValueType) -> Result<(), Error> {
        if !self.is_numeric() {
            return Ok(());
        }
        if !vt.is_integer() {
            return Err(QueryError::TypeMismatch(
                "numeric merge policy requires an integer value type",
            )
            .into());
        }
        // Average は From<u16> を要するので u8・i8・i16 には使えない
        let averages = matches!(
            vt,
            ValueType::Uint16
                | ValueType::Uint32
                | ValueType::Uint64
                | ValueType::Int32
                | ValueType::Int64
        );
        if self == Self::Average && !averages {
            return Err(
                QueryError::TypeMismatch("average is not supported for this integer type").into(),
            );
        }
        Ok(())
    }
}

// QueryPlan の組み立てでも Query と同じく Sum などの型の値を渡せるようにする
macro_rules! impl_from_policy {
    ($($t:ident),*) => {$(
        impl From<$t> for MergePolicyKind {
            fn from(_: $t) -> Self {
                Self::$t
            }
        }
    )*};
}

impl_from_policy!(
    Overwrite,
    KeepExisting,
    Sum,
    Max,
    Min,
    Average,
    SaturatingSub
);

/// [`QueryPlan::to_json`] が書き出す JSON の外側。形式を変えたときに古いデータを見分けるために版を持つ。
#[derive(Serialize, Deserialize)]
struct Versioned<P> {
    version: u32,
    plan: P,
}

/// クエリの演算木をそのまま表すデータ。
///
/// [`Query`] と違って入力源を持たず、入力は名前と値の型だけで表す。
/// そのため木を辿って表示したり、serde で保存・復元したりできる。
/// 評価するには [`bind`](Self::bind) で入力源を結びつけ、[`QueryBinder::build`] で [`Query`] にする。
///
/// 演算のメソッドは [`Query`] の同名のメソッドと同じ意味を持つ。
/// 型の検証は組み立てる途中では行わず、[`output_type`](Self::output_type)・[`from_json`](Self::from_json)・[`QueryBinder::build`] で行う。
///
/// ```
/// use spatial_id::collection::ValueType;
/// use spatial_id::query::merge_policy::{Max, Sum};
/// use spatial_id::query::FalloffPattern;
/// use spatial_id::query::plan::QueryPlan;
/// use spatial_id::SingleId;
/// use spatial_id::collection::mem::SpatialIdMap;
///
/// let plan = QueryPlan::input::<u32>("obstacles")
///     .falloff_x(20, 5, None, FalloffPattern::Linear, Max)
///     .merge(QueryPlan::input::<u32>("weather"), Sum);
/// assert_eq!(plan.output_type().unwrap(), ValueType::Uint32);
///
/// let json = plan.to_json().unwrap();
/// let saved = QueryPlan::from_json(&json).unwrap();
/// assert_eq!(saved, plan);
///
/// let mut obstacles = SpatialIdMap::new();
/// obstacles.insert(SingleId::new(20, 0, 100, 0).unwrap(), 10u32);
/// let risk = saved
///     .bind("obstacles", obstacles)
///     .bind("weather", SpatialIdMap::<u32>::new())
///     .build::<u32>()
///     .unwrap();
/// assert_eq!(risk.get(..).count(), 11);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
#[non_exhaustive]
pub enum QueryPlan {
    Input {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none", rename = "valueType")]
        value_type: Option<ValueType>,
    },
    ShiftF {
        z: u8,
        index: i32,
        input: Box<QueryPlan>,
    },
    ShiftX {
        z: u8,
        index: i32,
        input: Box<QueryPlan>,
    },
    ShiftY {
        z: u8,
        index: i32,
        input: Box<QueryPlan>,
    },
    ZoomOutFxy {
        z: u8,
        policy: MergePolicyKind,
        input: Box<QueryPlan>,
    },
    ExtrudeF {
        z: u8,
        start: i32,
        end: i32,
        policy: MergePolicyKind,
        input: Box<QueryPlan>,
    },
    ExtrudeX {
        z: u8,
        start: u32,
        end: u32,
        policy: MergePolicyKind,
        input: Box<QueryPlan>,
    },
    ExtrudeY {
        z: u8,
        start: u32,
        end: u32,
        policy: MergePolicyKind,
        input: Box<QueryPlan>,
    },
    FalloffF {
        z: u8,
        radius: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<Side>,
        #[serde(default)]
        pattern: FalloffPattern,
        policy: MergePolicyKind,
        input: Box<QueryPlan>,
    },
    FalloffX {
        z: u8,
        radius: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<Side>,
        #[serde(default)]
        pattern: FalloffPattern,
        policy: MergePolicyKind,
        input: Box<QueryPlan>,
    },
    FalloffY {
        z: u8,
        radius: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<Side>,
        #[serde(default)]
        pattern: FalloffPattern,
        policy: MergePolicyKind,
        input: Box<QueryPlan>,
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
        input: Box<QueryPlan>,
    },
    Merge {
        policy: MergePolicyKind,
        lhs: Box<QueryPlan>,
        rhs: Box<QueryPlan>,
    },
}

// MergePolicy は型ごとの別の型なので、実行時の MergePolicyKind から呼ぶには規則ごとに分岐を書き下す必要がある
macro_rules! with_policy_avg {
    ($policy:expr, $p:ident => $body:expr) => {
        Ok(match $policy {
            MergePolicyKind::Overwrite => {
                let $p = Overwrite;
                $body
            }
            MergePolicyKind::KeepExisting => {
                let $p = KeepExisting;
                $body
            }
            MergePolicyKind::Sum => {
                let $p = Sum;
                $body
            }
            MergePolicyKind::Max => {
                let $p = Max;
                $body
            }
            MergePolicyKind::Min => {
                let $p = Min;
                $body
            }
            MergePolicyKind::Average => {
                let $p = Average;
                $body
            }
            MergePolicyKind::SaturatingSub => {
                let $p = SaturatingSub;
                $body
            }
        })
    };
}

// Average は From<u16> を要するので u8・i8・i16 には使えず、Average のアームを書くとコンパイルできない
macro_rules! with_policy_no_avg {
    ($policy:expr, $p:ident => $body:expr) => {
        match $policy {
            MergePolicyKind::Overwrite => {
                let $p = Overwrite;
                Ok($body)
            }
            MergePolicyKind::KeepExisting => {
                let $p = KeepExisting;
                Ok($body)
            }
            MergePolicyKind::Sum => {
                let $p = Sum;
                Ok($body)
            }
            MergePolicyKind::Max => {
                let $p = Max;
                Ok($body)
            }
            MergePolicyKind::Min => {
                let $p = Min;
                Ok($body)
            }
            MergePolicyKind::Average => Err(QueryError::TypeMismatch(
                "average is not supported for this integer type",
            )
            .into()),
            MergePolicyKind::SaturatingSub => {
                let $p = SaturatingSub;
                Ok($body)
            }
        }
    };
}

// Average を実装するかどうかで使えるマクロが変わるので、型ごとの分岐をトレイトの実装に閉じ込める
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
        policy: MergePolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_extrude_f<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        start: i32,
        end: i32,
        policy: MergePolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_extrude_x<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        start: u32,
        end: u32,
        policy: MergePolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_extrude_y<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        start: u32,
        end: u32,
        policy: MergePolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_falloff_f<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        policy: MergePolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_falloff_x<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        policy: MergePolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_falloff_y<M: ReadMode>(
        q: Query<Self, M>,
        z: u8,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        policy: MergePolicyKind,
    ) -> Result<Query<Self, M>, Error>;

    fn apply_merge<M>(
        lhs: Query<Self, M>,
        rhs: Query<Self, M>,
        policy: MergePolicyKind,
    ) -> Result<Query<Self, M>, Error>
    where
        M: ReadMode<Join<M> = M>;
}

macro_rules! impl_plan_int {
    ($with:ident: $($t:ty),*) => {$(
        impl PlanInt for $t {
            fn apply_zoom_out<M: ReadMode>(
                q: Query<Self, M>, z: u8, policy: MergePolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.zoom_out_fxy(z, p))
            }

            fn apply_extrude_f<M: ReadMode>(
                q: Query<Self, M>, z: u8, start: i32, end: i32, policy: MergePolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.extrude_f(z, start, end, p))
            }

            fn apply_extrude_x<M: ReadMode>(
                q: Query<Self, M>, z: u8, start: u32, end: u32, policy: MergePolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.extrude_x(z, start, end, p))
            }

            fn apply_extrude_y<M: ReadMode>(
                q: Query<Self, M>, z: u8, start: u32, end: u32, policy: MergePolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.extrude_y(z, start, end, p))
            }

            fn apply_falloff_f<M: ReadMode>(
                q: Query<Self, M>, z: u8, radius: u32,
                direction: Option<Side>, pattern: FalloffPattern, policy: MergePolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.falloff_f(z, radius, direction, pattern, p))
            }

            fn apply_falloff_x<M: ReadMode>(
                q: Query<Self, M>, z: u8, radius: u32,
                direction: Option<Side>, pattern: FalloffPattern, policy: MergePolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.falloff_x(z, radius, direction, pattern, p))
            }

            fn apply_falloff_y<M: ReadMode>(
                q: Query<Self, M>, z: u8, radius: u32,
                direction: Option<Side>, pattern: FalloffPattern, policy: MergePolicyKind,
            ) -> Result<Query<Self, M>, Error> {
                $with!(policy, p => q.falloff_y(z, radius, direction, pattern, p))
            }

            fn apply_merge<M>(
                lhs: Query<Self, M>, rhs: Query<Self, M>, policy: MergePolicyKind,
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

// 入力と出力は DiskValue の型、木の中は QueryValue なので、その境界で値を変換する
struct Convert<In, Out>
where
    In: SafeValue + 'static,
    Out: SafeValue + 'static,
{
    convert: fn(&In) -> Result<Out, Error>,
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
            MergePolicyKind::Overwrite => {
                let $p = Overwrite;
                $body
            }
            MergePolicyKind::KeepExisting => {
                let $p = KeepExisting;
                $body
            }
            _ => unreachable!("numeric policy is compiled via compile_int"),
        }
    };
}

impl QueryPlan {
    /// 名前が `name` で値の型が `V` の入力を作る。
    pub fn input<V: DiskValue>(name: impl Into<String>) -> Self {
        Self::input_with_type(name, V::value_type())
    }

    /// 名前が `name` で値の型が `value_type` の入力を作る。値の型が実行時に決まるときに使う。
    pub fn input_with_type(name: impl Into<String>, value_type: ValueType) -> Self {
        Self::Input {
            name: name.into(),
            value_type: Some(value_type),
        }
    }

    /// [`Query::shift_f`] と同じ。
    pub fn shift_f(self, z: impl Into<u8>, index: i32) -> Self {
        Self::ShiftF {
            z: z.into(),
            index,
            input: Box::new(self),
        }
    }

    /// [`Query::shift_x`] と同じ。
    pub fn shift_x(self, z: impl Into<u8>, index: i32) -> Self {
        Self::ShiftX {
            z: z.into(),
            index,
            input: Box::new(self),
        }
    }

    /// [`Query::shift_y`] と同じ。
    pub fn shift_y(self, z: impl Into<u8>, index: i32) -> Self {
        Self::ShiftY {
            z: z.into(),
            index,
            input: Box::new(self),
        }
    }

    /// [`Query::zoom_out_fxy`] と同じ。
    pub fn zoom_out_fxy(self, z: impl Into<u8>, policy: impl Into<MergePolicyKind>) -> Self {
        Self::ZoomOutFxy {
            z: z.into(),
            policy: policy.into(),
            input: Box::new(self),
        }
    }

    /// [`Query::extrude_f`] と同じ。
    pub fn extrude_f(
        self,
        z: impl Into<u8>,
        start: i32,
        end: i32,
        policy: impl Into<MergePolicyKind>,
    ) -> Self {
        Self::ExtrudeF {
            z: z.into(),
            start,
            end,
            policy: policy.into(),
            input: Box::new(self),
        }
    }

    /// [`Query::extrude_x`] と同じ。
    pub fn extrude_x(
        self,
        z: impl Into<u8>,
        start: u32,
        end: u32,
        policy: impl Into<MergePolicyKind>,
    ) -> Self {
        Self::ExtrudeX {
            z: z.into(),
            start,
            end,
            policy: policy.into(),
            input: Box::new(self),
        }
    }

    /// [`Query::extrude_y`] と同じ。
    pub fn extrude_y(
        self,
        z: impl Into<u8>,
        start: u32,
        end: u32,
        policy: impl Into<MergePolicyKind>,
    ) -> Self {
        Self::ExtrudeY {
            z: z.into(),
            start,
            end,
            policy: policy.into(),
            input: Box::new(self),
        }
    }

    /// [`Query::falloff_f`] と同じ。
    pub fn falloff_f(
        self,
        z: impl Into<u8>,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        policy: impl Into<MergePolicyKind>,
    ) -> Self {
        Self::FalloffF {
            z: z.into(),
            radius,
            direction,
            pattern,
            policy: policy.into(),
            input: Box::new(self),
        }
    }

    /// [`Query::falloff_x`] と同じ。
    pub fn falloff_x(
        self,
        z: impl Into<u8>,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        policy: impl Into<MergePolicyKind>,
    ) -> Self {
        Self::FalloffX {
            z: z.into(),
            radius,
            direction,
            pattern,
            policy: policy.into(),
            input: Box::new(self),
        }
    }

    /// [`Query::falloff_y`] と同じ。
    pub fn falloff_y(
        self,
        z: impl Into<u8>,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        policy: impl Into<MergePolicyKind>,
    ) -> Self {
        Self::FalloffY {
            z: z.into(),
            radius,
            direction,
            pattern,
            policy: policy.into(),
            input: Box::new(self),
        }
    }

    /// [`Query::remap_or`] と同じ。変換後の値の型は `W` から決まる。
    pub fn remap_or<K: DiskValue, W: DiskValue>(
        self,
        table: impl IntoIterator<Item = (K, W)>,
        default: W,
    ) -> Self {
        Self::RemapOr {
            output_type: Some(W::value_type()),
            table: table
                .into_iter()
                .map(|(k, w)| (QueryValue::from_disk(&k), QueryValue::from_disk(&w)))
                .collect(),
            default: QueryValue::from_disk(&default),
            input: Box::new(self),
        }
    }

    /// [`Query::merge`] と同じ。
    pub fn merge(self, other: QueryPlan, policy: impl Into<MergePolicyKind>) -> Self {
        Self::Merge {
            policy: policy.into(),
            lhs: Box::new(self),
            rhs: Box::new(other),
        }
    }
}

impl QueryPlan {
    const JSON_VERSION: u32 = 1;

    /// [`to_json`](Self::to_json) で書き出した JSON 文字列から [`QueryPlan`] を復元する。
    ///
    /// 形式の版を確かめ、[`inputs`](Self::inputs) と [`output_type`](Self::output_type) で型を検証する。
    pub fn from_json(json: &str) -> Result<Self, Error> {
        let versioned: Versioned<QueryPlan> =
            serde_json::from_str(json).map_err(|e| QueryError::InvalidPlan(format!("{e}")))?;
        if versioned.version != Self::JSON_VERSION {
            return Err(QueryError::InvalidPlan(format!(
                "unsupported query plan version: {}",
                versioned.version
            ))
            .into());
        }
        let plan = versioned.plan;
        plan.inputs()?;
        plan.output_type()?;
        Ok(plan)
    }

    /// 形式の版を付けて JSON 文字列へ変換する。型は検証しない。
    ///
    /// serde の [`Serialize`] は版を付けずに木だけを書き出すので、保存するときはこちらを使う。
    pub fn to_json(&self) -> Result<String, Error> {
        serde_json::to_string(&Versioned {
            version: Self::JSON_VERSION,
            plan: self,
        })
        .map_err(|e| QueryError::InvalidPlan(format!("{e}")).into())
    }

    /// Wasm 内部ブリッジ用。版の付かない木を、型を検証せずに読む。
    #[doc(hidden)]
    pub fn __from_raw_json(json: &str) -> Result<Self, Error> {
        serde_json::from_str(json).map_err(|e| QueryError::InvalidPlan(format!("{e}")).into())
    }

    /// 名前が `name` の入力に同期の入力源 `source` を結びつけた [`QueryBinder`] を作る。
    pub fn bind<S>(self, name: impl Into<String>, source: S) -> QueryBinder
    where
        S: SyncSource + 'static,
        S::Value: DiskValue,
    {
        self.binder().bind(name, source)
    }

    /// 名前が `name` の入力に非同期の入力源 `source` を結びつけた [`QueryBinder`] を作る。
    pub fn bind_async<S>(self, name: impl Into<String>, source: S) -> QueryBinder<ReadAsync>
    where
        S: Source<Mode = ReadAsync> + 'static,
        S::Value: DiskValue,
    {
        self.binder().bind_async(name, source)
    }

    fn binder(self) -> QueryBinder {
        QueryBinder {
            plan: self,
            inputs: HashMap::new(),
            mode: PhantomData,
        }
    }

    /// 入力の名前と値の型の対応を返す。
    ///
    /// 値の型のない入力や、同じ名前で型の違う入力があるとエラーを返す。
    pub fn inputs(&self) -> Result<BTreeMap<String, ValueType>, Error> {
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

    /// 木全体の型を検証し、出力の値の型を返す。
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
                policy.check_type(&vt)?;
                Ok(vt)
            }
            Self::FalloffF { policy, input, .. }
            | Self::FalloffX { policy, input, .. }
            | Self::FalloffY { policy, input, .. } => {
                let vt = input.output_type()?;
                if !vt.is_integer() {
                    return Err(
                        QueryError::TypeMismatch("falloff requires an integer value type").into(),
                    );
                }
                policy.check_type(&vt)?;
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
                policy.check_type(&l)?;
                Ok(l)
            }
        }
    }

    // TS の Query.from で作った木は入力の型を持たないので None になりうる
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
                .wrap_unary(Convert::<T, QueryValue> {
                    convert: |v| Ok(QueryValue::from_disk(v)),
                })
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
                .wrap_unary(Convert::<QueryValue, T> {
                    convert: QueryValue::to_disk::<T>,
                })),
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

struct BoundInput {
    // 読み方は QueryBinder の M が型で持つので、ここでは区別しない
    node: QueryNode<QueryValue>,
    value_type: ValueType,
}

/// [`QueryPlan`] の入力に名前で入力源を結びつけ、評価できる [`Query`] を作る。
///
/// [`QueryPlan::bind`] か [`QueryPlan::bind_async`] で作る。
/// `M` は作る [`Query`] の読み方で、非同期の入力源を1つでも結びつけると [`ReadAsync`] になる。
pub struct QueryBinder<M: ReadMode = ReadSync> {
    plan: QueryPlan,
    inputs: HashMap<String, BoundInput>,
    mode: PhantomData<fn() -> M>,
}

impl<M: ReadMode> QueryBinder<M> {
    // 値の型を消した木を持つので、読み方は呼び出し側が N で決める
    fn insert<V: DiskValue + SafeValue + 'static, N: ReadMode, SM: ReadMode>(
        self,
        name: impl Into<String>,
        source: Query<V, SM>,
    ) -> QueryBinder<N> {
        let Self {
            plan, mut inputs, ..
        } = self;
        let node = source
            .wrap_unary(Convert::<V, QueryValue> {
                convert: |v| Ok(QueryValue::from_disk(v)),
            })
            .0;
        inputs.insert(
            name.into(),
            BoundInput {
                node,
                value_type: V::value_type(),
            },
        );
        QueryBinder {
            plan,
            inputs,
            mode: PhantomData,
        }
    }

    /// 名前が `name` の入力に同期の入力源 `source` を結びつける。
    pub fn bind<S>(self, name: impl Into<String>, source: S) -> Self
    where
        S: SyncSource + 'static,
        S::Value: DiskValue,
    {
        self.insert(name, source.query())
    }

    /// 名前が `name` の入力に非同期の入力源 `source` を結びつける。作る [`Query`] は [`ReadAsync`] になる。
    pub fn bind_async<S>(self, name: impl Into<String>, source: S) -> QueryBinder<ReadAsync>
    where
        S: Source<Mode = ReadAsync> + 'static,
        S::Value: DiskValue,
    {
        self.insert(name, source.query())
    }

    fn check_bindings<W: DiskValue>(&self) -> Result<(), Error> {
        let required = self.plan.inputs()?;
        if self.plan.output_type()? != W::value_type() {
            return Err(QueryError::TypeMismatch(
                "requested output type does not match query plan outputType",
            )
            .into());
        }
        for (name, expected) in &required {
            let Some(bound) = self.inputs.get(name.as_str()) else {
                return Err(QueryError::UnboundInput(name.clone()).into());
            };
            if &bound.value_type != expected {
                return Err(QueryError::TypeMismatch(
                    "bound source value type does not match query plan",
                )
                .into());
            }
        }
        if let Some(name) = self
            .inputs
            .keys()
            .find(|name| !required.contains_key(*name))
        {
            return Err(QueryError::UnusedInput(name.clone()).into());
        }
        Ok(())
    }

    /// 出力の値の型が `W` の [`Query`] を作る。
    ///
    /// 次のどれかに当たるとエラーを返す。
    /// - 演算と値の型が合わない、または出力の値の型が `W` でない
    /// - 結びつけていない入力がある（[`QueryError::UnboundInput`]）
    /// - 木にない名前の入力を結びつけた（[`QueryError::UnusedInput`]）
    /// - 演算のパラメーターが正しくない（[`Query::validate`] と同じ検証）
    pub fn build<W: DiskValue + SafeValue + 'static>(self) -> Result<Query<W, M>, Error>
    where
        M: ReadMode<Join<M> = M>,
    {
        self.check_bindings::<W>()?;
        let query = self
            .plan
            .compile_value::<M>(&|name| match self.inputs.get(name) {
                Some(bound) => Ok(Query::new(bound.node.clone())),
                None => Err(QueryError::UnboundInput(String::from(name)).into()),
            })?
            .wrap_unary(Convert::<QueryValue, W> {
                convert: QueryValue::to_disk::<W>,
            });
        query.validate()?;
        Ok(query)
    }
}

impl QueryPlan {
    /// Wasm 内部ブリッジ用。各入力名を `resolve` で [`Query`] へ解決し、評価できる [`Query`] を組み立てる。
    ///
    /// 値の型のない入力を許す。その入力を通る数値の演算は `i64` で計算する。
    #[doc(hidden)]
    pub fn compile<M>(
        &self,
        resolve: &impl Fn(&str) -> Result<Query<QueryValue, M>, Error>,
    ) -> Result<Query<QueryValue, M>, Error>
    where
        M: ReadMode<Join<M> = M>,
    {
        self.compile_value(resolve)
    }
}
