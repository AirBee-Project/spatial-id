#[cfg(test)]
mod test;

use crate::collection::ValueType;
use crate::query::merge_policy::{Average, KeepExisting, Max, Min, Overwrite, SaturatingSub, Sum};
use crate::query::{
    FalloffPattern, Query, QueryError, QueryIter, ReadMode, SafeValue, UnaryOperator,
};
use crate::{Error, RangeId, Side};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// 言語をまたいで扱うクエリの値。
///
/// JSON では `null`・真偽値・64 ビット符号付き整数・文字列と 1 対 1 に対応する。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryValue {
    /// 値なし（Rust の `()`、JS の `undefined`、JSON の `null`）。
    Empty,
    Bool(bool),
    Int(i64),
    String(Arc<str>),
}

impl Serialize for QueryValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Empty => serializer.serialize_unit(),
            Self::Bool(b) => serializer.serialize_bool(*b),
            Self::Int(n) => serializer.serialize_i64(*n),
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
                i64::try_from(v)
                    .map(QueryValue::Int)
                    .map_err(|_| E::custom("integer out of i64 range"))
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

/// 空間 3 軸のどれか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Axis {
    F,
    X,
    Y,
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
}

/// クエリの演算木を表す宣言的な表現。JSON との相互変換と、[`Query`] へのコンパイルを担う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
#[non_exhaustive]
pub enum QueryPlan {
    Input {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none", rename = "valueType")]
        value_type: Option<ValueType>,
    },
    Shift {
        axis: Axis,
        z: u8,
        index: i32,
        input: Box<QueryPlan>,
    },
    ZoomOutFxy {
        z: u8,
        policy: MergePolicyKind,
        input: Box<QueryPlan>,
    },
    Extrude {
        axis: Axis,
        z: u8,
        start: i64,
        end: i64,
        policy: MergePolicyKind,
        input: Box<QueryPlan>,
    },
    Falloff {
        axis: Axis,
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

struct ValueToInt;

impl UnaryOperator<QueryValue, i64> for ValueToInt {
    fn validate(&self) -> Result<(), Error> {
        Ok(())
    }

    fn run<'a>(&'a self, input: QueryIter<'a, QueryValue>) -> Result<QueryIter<'a, i64>, Error> {
        Ok(QueryIter::new(input.map(|item| {
            item.and_then(|(id, v)| match v {
                QueryValue::Int(n) => Ok((id, n)),
                _ => {
                    Err(QueryError::TypeMismatch("a numeric query value must be an integer").into())
                }
            })
        })))
    }

    fn reverse_target(&self, output_target: RangeId, out: &mut Vec<RangeId>) {
        out.push(output_target);
    }

    fn input_bounds(&self, bounds: Vec<RangeId>) -> Vec<RangeId> {
        bounds
    }
}

struct IntToValue;

impl UnaryOperator<i64, QueryValue> for IntToValue {
    fn validate(&self) -> Result<(), Error> {
        Ok(())
    }

    fn run<'a>(&'a self, input: QueryIter<'a, i64>) -> Result<QueryIter<'a, QueryValue>, Error> {
        Ok(QueryIter::new(
            input.map(|item| item.map(|(id, n)| (id, QueryValue::Int(n)))),
        ))
    }

    fn reverse_target(&self, output_target: RangeId, out: &mut Vec<RangeId>) {
        out.push(output_target);
    }

    fn input_bounds(&self, bounds: Vec<RangeId>) -> Vec<RangeId> {
        bounds
    }
}

macro_rules! dispatch_int_policy {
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

fn apply_shift<V: SafeValue + 'static, M: ReadMode>(
    q: Query<V, M>,
    axis: Axis,
    z: u8,
    index: i32,
) -> Query<V, M> {
    match axis {
        Axis::F => q.shift_f(z, index),
        Axis::X => q.shift_x(z, index),
        Axis::Y => q.shift_y(z, index),
    }
}

fn apply_extrude<V, M, P>(
    q: Query<V, M>,
    axis: Axis,
    z: u8,
    start: i64,
    end: i64,
    policy: P,
) -> Result<Query<V, M>, Error>
where
    V: SafeValue + 'static,
    M: ReadMode,
    P: crate::query::merge_policy::MergePolicy<V>,
{
    let range_err = || {
        Error::from(QueryError::InvalidParameter(
            "extrude の範囲が型に収まらない",
        ))
    };
    Ok(match axis {
        Axis::F => q.extrude_f(
            z,
            i32::try_from(start).map_err(|_| range_err())?,
            i32::try_from(end).map_err(|_| range_err())?,
            policy,
        ),
        Axis::X => q.extrude_x(
            z,
            u32::try_from(start).map_err(|_| range_err())?,
            u32::try_from(end).map_err(|_| range_err())?,
            policy,
        ),
        Axis::Y => q.extrude_y(
            z,
            u32::try_from(start).map_err(|_| range_err())?,
            u32::try_from(end).map_err(|_| range_err())?,
            policy,
        ),
    })
}

impl QueryPlan {
    /// JSON 文字列から [`QueryPlan`] を復元する。
    pub fn from_json(json: &str) -> Result<Self, Error> {
        serde_json::from_str(json)
            .map_err(|e| QueryError::InvalidPlan(alloc::format!("{e}")).into())
    }

    /// [`QueryPlan`] を JSON 文字列へ変換する。
    pub fn to_json(&self) -> Result<String, Error> {
        serde_json::to_string(self)
            .map_err(|e| QueryError::InvalidPlan(alloc::format!("{e}")).into())
    }

    /// 各入力名を `resolve` で [`Query`] へ解決し、実行可能な [`Query<QueryValue, M>`] を組み立てる。
    pub fn compile<M>(
        &self,
        resolve: &impl Fn(&str) -> Result<Query<QueryValue, M>, Error>,
    ) -> Result<Query<QueryValue, M>, Error>
    where
        M: ReadMode<Join<M> = M>,
    {
        self.compile_value(resolve)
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
            Self::Shift {
                axis,
                z,
                index,
                input,
            } => Ok(apply_shift(
                input.compile_value(resolve)?,
                *axis,
                *z,
                *index,
            )),
            Self::ZoomOutFxy { z, policy, input } => {
                if policy.is_numeric() {
                    Ok(self.compile_int(resolve)?.wrap_unary(IntToValue))
                } else {
                    let q = input.compile_value(resolve)?;
                    Ok(dispatch_any_policy!(*policy, p => q.zoom_out_fxy(*z, p)))
                }
            }
            Self::Extrude {
                axis,
                z,
                start,
                end,
                policy,
                input,
            } => {
                if policy.is_numeric() {
                    Ok(self.compile_int(resolve)?.wrap_unary(IntToValue))
                } else {
                    let q = input.compile_value(resolve)?;
                    dispatch_any_policy!(*policy, p => apply_extrude(q, *axis, *z, *start, *end, p))
                }
            }
            Self::Falloff { .. } => Ok(self.compile_int(resolve)?.wrap_unary(IntToValue)),
            Self::RemapOr {
                table,
                default,
                input,
                ..
            } => Ok(input
                .compile_value(resolve)?
                .remap_or(table.iter().cloned(), default.clone())),
            Self::Merge { policy, lhs, rhs } => {
                if policy.is_numeric() {
                    Ok(self.compile_int(resolve)?.wrap_unary(IntToValue))
                } else {
                    let l = lhs.compile_value(resolve)?;
                    let r = rhs.compile_value(resolve)?;
                    Ok(dispatch_any_policy!(*policy, p => l.merge(r, p)))
                }
            }
        }
    }

    fn compile_int<M>(
        &self,
        resolve: &impl Fn(&str) -> Result<Query<QueryValue, M>, Error>,
    ) -> Result<Query<i64, M>, Error>
    where
        M: ReadMode<Join<M> = M>,
    {
        match self {
            Self::Input { .. } | Self::RemapOr { .. } => {
                Ok(self.compile_value(resolve)?.wrap_unary(ValueToInt))
            }
            Self::Shift {
                axis,
                z,
                index,
                input,
            } => Ok(apply_shift(input.compile_int(resolve)?, *axis, *z, *index)),
            Self::ZoomOutFxy { z, policy, input } => {
                let q = input.compile_int(resolve)?;
                Ok(dispatch_int_policy!(*policy, p => q.zoom_out_fxy(*z, p)))
            }
            Self::Extrude {
                axis,
                z,
                start,
                end,
                policy,
                input,
            } => {
                let q = input.compile_int(resolve)?;
                dispatch_int_policy!(*policy, p => apply_extrude(q, *axis, *z, *start, *end, p))
            }
            Self::Falloff {
                axis,
                z,
                radius,
                direction,
                pattern,
                policy,
                input,
            } => {
                let q = input.compile_int(resolve)?;
                Ok(dispatch_int_policy!(*policy, p => match axis {
                    Axis::F => q.falloff_f(*z, *radius, *direction, *pattern, p),
                    Axis::X => q.falloff_x(*z, *radius, *direction, *pattern, p),
                    Axis::Y => q.falloff_y(*z, *radius, *direction, *pattern, p),
                }))
            }
            Self::Merge { policy, lhs, rhs } => {
                let l = lhs.compile_int(resolve)?;
                let r = rhs.compile_int(resolve)?;
                Ok(dispatch_int_policy!(*policy, p => l.merge(r, p)))
            }
        }
    }
}
