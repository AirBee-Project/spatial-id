//! spatial-id の `Query` を JS から組み立てて評価する。
//!
//! JS は演算を後置記法で積む（入力を積んでから演算を呼ぶ）。評価するメソッドは自身を消費するので、
//! 1つの [`Query`] は1回だけ評価できる。
//!
//! 数値の演算や数値の [`Policy`] を含むときは入力から `i64` として評価し、そうでなければ [`Value`] のまま評価する。

use crate::codec::{decode_all, encode_entries};
use crate::http::HttpSpatialIdMap;
use crate::map::SpatialIdMap;
use crate::set::SpatialIdSet;
use crate::value::{Failure, JsErrorKind, Value};
use futures_util::TryStreamExt;
use futures_util::future::{AbortHandle, Abortable, Aborted};
use js_sys::Array;
use spatial_id::collection::ValueType;
use spatial_id::collection::mem::{SpatialIdMap as InnerMap, SpatialIdSet as InnerSet};
use spatial_id::query::expr::{CompiledExpr, ExprValue};
use spatial_id::query::merge_policy::{
    Average, KeepExisting, Max, Min, Overwrite, SaturatingSub, Sum,
};
use spatial_id::query::{
    FalloffPattern, Query as Inner, QueryIter, QueryOutput, QueryStream, ReadAsync, ReadMode,
    ReadSync, SafeValue, Source, SyncSource,
};
use spatial_id::{FlexId, RangeId, Side};
use wasm_bindgen::prelude::*;
use web_sys::AbortSignal;

struct IntMap {
    map: InnerMap<Value>,
    failure: Failure,
}

impl IntMap {
    fn convert(failure: &Failure, value: Value) -> Result<i64, spatial_id::Error> {
        match value {
            Value::Int(n) => Ok(n),
            _ => Err(failure
                .fail(JsErrorKind::Type(
                    "a numeric query value must be an integer",
                ))
                .into()),
        }
    }
}

impl Source for IntMap {
    type Value = i64;
    type Mode = ReadSync;

    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, i64> {
        let failure = self.failure.clone();
        Box::pin(futures_util::StreamExt::map(
            self.map.read_async(targets),
            move |item| item.and_then(|(id, value)| Ok((id, Self::convert(&failure, value)?))),
        ))
    }
}

impl SyncSource for IntMap {
    fn read<'a>(&'a self, targets: &[RangeId]) -> Result<QueryIter<'a, i64>, spatial_id::Error> {
        let failure = self.failure.clone();
        Ok(QueryIter::from_ordered(self.map.read(targets)?.map(
            move |item| item.and_then(|(id, value)| Ok((id, Self::convert(&failure, value)?))),
        )))
    }
}

enum QueryNode<M: ReadMode> {
    Js(Inner<Value, M>, Option<ValueType>),
    Int(Inner<i64, M>, ValueType),
}

impl<M: ReadMode> QueryNode<M> {
    fn validate(&self) -> Result<(), spatial_id::Error> {
        match self {
            Self::Js(q, _) => q.validate(),
            Self::Int(q, _) => q.validate(),
        }
    }

    fn output<'a, V: SafeValue + 'static>(
        query: &'a Inner<V, M>,
        targets: Vec<RangeId>,
        overlapping: bool,
    ) -> QueryOutput<'a, V, M> {
        if overlapping {
            query.get_overlapping(targets)
        } else {
            query.get(targets)
        }
    }

    fn int_to_value(n: i64, failure: &Failure) -> Result<Value, spatial_id::Error> {
        Value::int(n).ok_or_else(|| {
            failure
                .fail(JsErrorKind::Range(
                    "a query value exceeds the safe integer range",
                ))
                .into()
        })
    }

    async fn collect_values<C>(
        self,
        targets: Vec<RangeId>,
        overlapping: bool,
        failure: &Failure,
    ) -> Result<C, spatial_id::Error>
    where
        C: Default + Extend<(RangeId, Value)>,
    {
        match self {
            Self::Js(q, _) => Self::output(&q, targets, overlapping).try_collect().await,
            Self::Int(q, _) => {
                futures_util::StreamExt::map(Self::output(&q, targets, overlapping), |r| {
                    r.and_then(|(id, n)| Ok((id, Self::int_to_value(n, failure)?)))
                })
                .try_collect()
                .await
            }
        }
    }

    async fn collect_set_async(self) -> Result<InnerSet, spatial_id::Error> {
        match self {
            Self::Js(q, _) => {
                Self::output(&q, vec![RangeId::WHOLE], false)
                    .map_ok(|(id, _)| id)
                    .try_collect()
                    .await
            }
            Self::Int(q, _) => {
                Self::output(&q, vec![RangeId::WHOLE], false)
                    .map_ok(|(id, _)| id)
                    .try_collect()
                    .await
            }
        }
    }
}

impl QueryNode<ReadSync> {
    fn collect_flex_ids(
        self,
        targets: Vec<RangeId>,
        overlapping: bool,
        failure: &Failure,
    ) -> Result<Vec<(FlexId, Value)>, spatial_id::Error> {
        match self {
            Self::Js(q, _) => Self::output(&q, targets, overlapping).flex_ids().collect(),
            Self::Int(q, _) => Self::output(&q, targets, overlapping)
                .flex_ids()
                .map(|r| r.and_then(|(id, n)| Ok((id, Self::int_to_value(n, failure)?))))
                .collect(),
        }
    }

    fn collect_map(self, failure: &Failure) -> Result<InnerMap<Value>, spatial_id::Error> {
        match self {
            Self::Js(q, _) => q.get(..).collect(),
            Self::Int(q, _) => q
                .get(..)
                .map(|r| r.and_then(|(id, n)| Ok((id, Self::int_to_value(n, failure)?))))
                .collect(),
        }
    }

    fn collect_set(self) -> Result<InnerSet, spatial_id::Error> {
        match self {
            Self::Js(q, _) => q.get(..).map(|r| r.map(|(id, _)| id)).collect(),
            Self::Int(q, _) => q.get(..).map(|r| r.map(|(id, _)| id)).collect(),
        }
    }
}

// 読み方は型引数でしか区別できないので、同期と非同期に分けて持つ
enum Entry {
    Sync(QueryNode<ReadSync>),
    Async(QueryNode<ReadAsync>),
}

macro_rules! with_entry {
    ($entry:expr, $node:ident => $body:expr) => {
        match $entry {
            Entry::Sync($node) => $body,
            Entry::Async($node) => $body,
        }
    };
}

macro_rules! map_entry {
    ($entry:expr, $node:ident => $body:expr) => {
        match $entry {
            Entry::Sync($node) => Entry::Sync($body),
            Entry::Async($node) => Entry::Async($body),
        }
    };
}

macro_rules! join_entries {
    ($lhs:expr, $rhs:expr, ($l:ident, $r:ident) => $body:expr) => {
        match ($lhs, $rhs) {
            (Entry::Sync($l), Entry::Sync($r)) => Entry::Sync($body),
            (Entry::Sync($l), Entry::Async($r)) => Entry::Async($body),
            (Entry::Async($l), Entry::Sync($r)) => Entry::Async($body),
            (Entry::Async($l), Entry::Async($r)) => Entry::Async($body),
        }
    };
}

/// `AbortSignal` の abort のリスナー。落とすとリスナーを外す。
struct Abort(AbortSignal, Closure<dyn FnMut()>);

impl Abort {
    /// `signal` が中断されたら `future` を drop し、`signal.reason` を返す。
    async fn run<F: Future>(signal: Option<AbortSignal>, future: F) -> Result<F::Output, JsValue> {
        let Some(signal) = signal else {
            return Ok(future.await);
        };
        if signal.aborted() {
            return Err(signal.reason());
        }
        let (handle, registration) = AbortHandle::new_pair();
        let listener = Closure::<dyn FnMut()>::new(move || handle.abort());
        signal.add_event_listener_with_callback("abort", listener.as_ref().unchecked_ref())?;
        let abort = Abort(signal, listener);
        Abortable::new(future, registration)
            .await
            .map_err(|Aborted| abort.0.reason())
    }
}

impl Drop for Abort {
    fn drop(&mut self) {
        let _ = self
            .0
            .remove_event_listener_with_callback("abort", self.1.as_ref().unchecked_ref());
    }
}

#[derive(Clone, Copy)]
enum Policy {
    Overwrite,
    KeepExisting,
    Sum,
    Max,
    Min,
    Average,
    SaturatingSub,
}

impl TryFrom<u8> for Policy {
    type Error = JsError;

    fn try_from(code: u8) -> Result<Self, Self::Error> {
        Ok(match code {
            0 => Self::Overwrite,
            1 => Self::KeepExisting,
            2 => Self::Sum,
            3 => Self::Max,
            4 => Self::Min,
            5 => Self::Average,
            6 => Self::SaturatingSub,
            _ => return Err(JsError::new("unknown merge policy")),
        })
    }
}

macro_rules! any_policy {
    ($policy:expr, $p:ident => $body:expr) => {
        match $policy {
            Policy::Overwrite => {
                let $p = Overwrite;
                $body
            }
            Policy::KeepExisting => {
                let $p = KeepExisting;
                $body
            }
            _ => return Err(JsError::new("numeric merge policy requires numeric inputs")),
        }
    };
}

macro_rules! int_policy {
    ($policy:expr, $p:ident => $body:expr) => {
        match $policy {
            Policy::Overwrite => {
                let $p = Overwrite;
                $body
            }
            Policy::KeepExisting => {
                let $p = KeepExisting;
                $body
            }
            Policy::Sum => {
                let $p = Sum;
                $body
            }
            Policy::Max => {
                let $p = Max;
                $body
            }
            Policy::Min => {
                let $p = Min;
                $body
            }
            Policy::Average => {
                let $p = Average;
                $body
            }
            Policy::SaturatingSub => {
                let $p = SaturatingSub;
                $body
            }
        }
    };
}

#[wasm_bindgen]
#[derive(Default)]
pub struct Query {
    stack: Vec<Entry>,
    failure: Failure,
}

impl Query {
    fn pop(&mut self) -> Result<Entry, JsError> {
        self.stack
            .pop()
            .ok_or_else(|| JsError::new("the query has no input"))
    }

    fn single(&mut self) -> Result<Entry, JsError> {
        let entry = self.pop()?;
        if !self.stack.is_empty() {
            return Err(JsError::new("the query has unused inputs"));
        }
        Ok(entry)
    }

    fn single_sync(&mut self) -> Result<QueryNode<ReadSync>, JsError> {
        match self.single()? {
            Entry::Sync(node) => Ok(node),
            Entry::Async(_) => Err(JsError::new(
                "the query reads an HTTP collection and can only be evaluated asynchronously",
            )),
        }
    }

    fn targets(targets: Option<Vec<f64>>) -> Result<Vec<RangeId>, JsError> {
        match targets {
            Some(ids) => decode_all(&ids),
            None => Ok(vec![RangeId::WHOLE]),
        }
    }

    /// 評価中に覚えた JS 側の失敗があればそれを優先して返す。
    fn finish<T>(&self, result: Result<T, spatial_id::Error>) -> Result<T, JsValue> {
        if let Some(error) = self.failure.take() {
            return Err(error);
        }
        result.map_err(|e| JsError::new(&e.to_string()).into())
    }
}

#[wasm_bindgen]
impl Query {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    #[wasm_bindgen(js_name = pushMap)]
    pub fn push_map(&mut self, map: &SpatialIdMap, numeric: bool) {
        // 木の節は参照カウントで共有されるので、複製は根だけで済む
        let map = map.0.clone();
        let node = if numeric {
            QueryNode::Int(
                IntMap {
                    map,
                    failure: self.failure.clone(),
                }
                .query(),
                ValueType::Int64,
            )
        } else {
            let inferred = map.iter().flex_ids().next().map(|(_, v)| v.value_type());
            QueryNode::Js(map.query(), inferred)
        };
        self.stack.push(Entry::Sync(node));
    }

    #[wasm_bindgen(js_name = pushHttpMap)]
    pub fn push_http_map(&mut self, map: &HttpSpatialIdMap, numeric: bool) {
        let remote = map.remote();
        let value_type = remote.value_type();
        let node = if numeric {
            QueryNode::Int(remote.query_int(&self.failure), value_type)
        } else {
            QueryNode::Js(remote.query_js(&self.failure), Some(value_type))
        };
        self.stack.push(Entry::Async(node));
    }

    /// `axis` は 0 が F、1 が X、2 が Y。
    pub fn shift(&mut self, axis: u8, z: f64, index: f64) -> Result<(), JsError> {
        let z: u8 = Value::parse_int(z, "z")?;
        let index: i32 = Value::parse_int(index, "index")?;
        macro_rules! shift {
            ($q:expr) => {
                match axis {
                    0 => $q.shift_f(z, index),
                    1 => $q.shift_x(z, index),
                    2 => $q.shift_y(z, index),
                    _ => return Err(JsError::new("unknown axis")),
                }
            };
        }
        let entry = map_entry!(self.pop()?, n => match n {
            QueryNode::Js(q, ty) => QueryNode::Js(shift!(q), ty),
            QueryNode::Int(q, ty) => QueryNode::Int(shift!(q), ty),
        });
        self.stack.push(entry);
        Ok(())
    }

    #[wasm_bindgen(js_name = zoomOutFxy)]
    pub fn zoom_out_fxy(&mut self, z: f64, policy: u8) -> Result<(), JsError> {
        let z: u8 = Value::parse_int(z, "z")?;
        let policy = Policy::try_from(policy)?;
        let entry = map_entry!(self.pop()?, n => match n {
            QueryNode::Js(q, ty) => QueryNode::Js(any_policy!(policy, p => q.zoom_out_fxy(z, p)), ty),
            QueryNode::Int(q, ty) => QueryNode::Int(int_policy!(policy, p => q.zoom_out_fxy(z, p)), ty),
        });
        self.stack.push(entry);
        Ok(())
    }

    /// `axis` は 0 が F、1 が X、2 が Y。
    pub fn extrude(
        &mut self,
        axis: u8,
        z: f64,
        start: f64,
        end: f64,
        policy: u8,
    ) -> Result<(), JsError> {
        let z: u8 = Value::parse_int(z, "z")?;
        let policy = Policy::try_from(policy)?;
        macro_rules! extrude {
            ($q:expr, $p:ident) => {
                match axis {
                    0 => $q.extrude_f(
                        z,
                        Value::parse_int(start, "start")?,
                        Value::parse_int(end, "end")?,
                        $p,
                    ),
                    1 => $q.extrude_x(
                        z,
                        Value::parse_int(start, "start")?,
                        Value::parse_int(end, "end")?,
                        $p,
                    ),
                    2 => $q.extrude_y(
                        z,
                        Value::parse_int(start, "start")?,
                        Value::parse_int(end, "end")?,
                        $p,
                    ),
                    _ => return Err(JsError::new("unknown axis")),
                }
            };
        }
        let entry = map_entry!(self.pop()?, n => match n {
            QueryNode::Js(q, ty) => QueryNode::Js(any_policy!(policy, p => extrude!(q, p)), ty),
            QueryNode::Int(q, ty) => QueryNode::Int(int_policy!(policy, p => extrude!(q, p)), ty),
        });
        self.stack.push(entry);
        Ok(())
    }

    /// `axis` は 0 が F、1 が X、2 が Y。`direction` は 0 が座標の小さい側、1 が大きい側で、省くと両側。
    pub fn falloff(
        &mut self,
        axis: u8,
        z: f64,
        radius: f64,
        direction: Option<u8>,
        pattern: u8,
        policy: u8,
    ) -> Result<(), JsError> {
        let z: u8 = Value::parse_int(z, "z")?;
        let radius: u32 = Value::parse_int(radius, "radius")?;
        let direction = match direction {
            None => None,
            Some(0) => Some(Side::Lower),
            Some(1) => Some(Side::Upper),
            Some(_) => return Err(JsError::new("unknown direction")),
        };
        let pattern = match pattern {
            0 => FalloffPattern::Linear,
            1 => FalloffPattern::QuadraticIn,
            2 => FalloffPattern::QuadraticOut,
            _ => return Err(JsError::new("unknown falloff pattern")),
        };
        let policy = Policy::try_from(policy)?;
        let entry = map_entry!(self.pop()?, n => match n {
            QueryNode::Int(q, ty) => QueryNode::Int(int_policy!(policy, p => match axis {
                0 => q.falloff_f(z, radius, direction, pattern, p),
                1 => q.falloff_x(z, radius, direction, pattern, p),
                2 => q.falloff_y(z, radius, direction, pattern, p),
                _ => return Err(JsError::new("unknown axis")),
            }), ty),
            QueryNode::Js(..) => return Err(JsError::new("falloff requires numeric inputs")),
        });
        self.stack.push(entry);
        Ok(())
    }

    pub fn filter(&mut self, expr: &str) -> Result<(), JsError> {
        let failure = self.failure.clone();
        let entry = match self.pop()? {
            Entry::Sync(n) => Entry::Sync(match n {
                QueryNode::Int(q, ty) => {
                    let compiled =
                        CompiledExpr::compile(expr, ty.clone(), Some(&ValueType::Boolean))
                            .map_err(|e| JsError::new(&e.to_string()))?;
                    QueryNode::Int(
                        ExprAdapter::<i64, i64, ReadSync>::new(
                            q,
                            compiled,
                            ty.clone(),
                            failure,
                            true,
                        )
                        .query(),
                        ty,
                    )
                }
                QueryNode::Js(q, ty) => {
                    let (compiled, input_ty) =
                        compile_for_js(expr, ty.clone(), Some(&ValueType::Boolean))?;
                    QueryNode::Js(
                        ExprAdapter::<Value, Value, ReadSync>::new(
                            q, compiled, input_ty, failure, true,
                        )
                        .query(),
                        ty,
                    )
                }
            }),
            Entry::Async(n) => Entry::Async(match n {
                QueryNode::Int(q, ty) => {
                    let compiled =
                        CompiledExpr::compile(expr, ty.clone(), Some(&ValueType::Boolean))
                            .map_err(|e| JsError::new(&e.to_string()))?;
                    QueryNode::Int(
                        ExprAdapter::<i64, i64, ReadAsync>::new(
                            q,
                            compiled,
                            ty.clone(),
                            failure,
                            true,
                        )
                        .query(),
                        ty,
                    )
                }
                QueryNode::Js(q, ty) => {
                    let (compiled, input_ty) =
                        compile_for_js(expr, ty.clone(), Some(&ValueType::Boolean))?;
                    QueryNode::Js(
                        ExprAdapter::<Value, Value, ReadAsync>::new(
                            q, compiled, input_ty, failure, true,
                        )
                        .query(),
                        ty,
                    )
                }
            }),
        };
        self.stack.push(entry);
        Ok(())
    }

    pub fn map(&mut self, expr: &str, output_type: Option<String>) -> Result<(), JsError> {
        let expected = match output_type {
            Some(name) => Some(
                CompiledExpr::parse_value_type(&name)
                    .ok_or_else(|| JsError::new(&format!("unknown value type: {name}")))?,
            ),
            None => None,
        };
        let failure = self.failure.clone();
        macro_rules! map_node {
            ($mode:ty, $n:expr) => {
                match $n {
                    QueryNode::Int(q, ty) => {
                        let compiled = CompiledExpr::compile(expr, ty.clone(), expected.as_ref())
                            .map_err(|e| JsError::new(&e.to_string()))?;
                        let out_ty = compiled.output_type().clone();
                        if is_int_type(&out_ty) {
                            QueryNode::Int(
                                ExprAdapter::<i64, i64, $mode>::new(
                                    q, compiled, ty, failure, false,
                                )
                                .query(),
                                out_ty,
                            )
                        } else {
                            QueryNode::Js(
                                ExprAdapter::<i64, Value, $mode>::new(
                                    q, compiled, ty, failure, false,
                                )
                                .query(),
                                Some(out_ty),
                            )
                        }
                    }
                    QueryNode::Js(q, ty) => {
                        let (compiled, input_ty) = compile_for_js(expr, ty, expected.as_ref())?;
                        let out_ty = compiled.output_type().clone();
                        if is_int_type(&out_ty) {
                            QueryNode::Int(
                                ExprAdapter::<Value, i64, $mode>::new(
                                    q, compiled, input_ty, failure, false,
                                )
                                .query(),
                                out_ty,
                            )
                        } else {
                            QueryNode::Js(
                                ExprAdapter::<Value, Value, $mode>::new(
                                    q, compiled, input_ty, failure, false,
                                )
                                .query(),
                                Some(out_ty),
                            )
                        }
                    }
                }
            };
        }
        let entry = match self.pop()? {
            Entry::Sync(n) => Entry::Sync(map_node!(ReadSync, n)),
            Entry::Async(n) => Entry::Async(map_node!(ReadAsync, n)),
        };
        self.stack.push(entry);
        Ok(())
    }

    pub fn merge(&mut self, policy: u8) -> Result<(), JsError> {
        let policy = Policy::try_from(policy)?;
        let rhs = self.pop()?;
        let lhs = self.pop()?;
        let entry = join_entries!(lhs, rhs, (l, r) => match (l, r) {
            (QueryNode::Js(l, ty_l), QueryNode::Js(r, ty_r)) => {
                let ty = if ty_l == ty_r { ty_l } else { None };
                QueryNode::Js(any_policy!(policy, p => l.merge(r, p)), ty)
            }
            (QueryNode::Int(l, ty_l), QueryNode::Int(r, ty_r)) => {
                let ty = if ty_l == ty_r { ty_l } else { ValueType::Int64 };
                QueryNode::Int(int_policy!(policy, p => l.merge(r, p)), ty)
            }
            _ => return Err(JsError::new("mismatched query value modes")),
        });
        self.stack.push(entry);
        Ok(())
    }

    pub fn validate(mut self) -> Result<(), JsValue> {
        let result = with_entry!(self.single()?, n => n.validate());
        self.finish(result)
    }

    /// `targets` の中にある部分を `[FlexId の数値列, 値の配列]` で返す。`targets` を省くと全体を返す。
    ///
    /// `overlapping` のとき `targets` で切り取らない。
    #[wasm_bindgen(unchecked_return_type = "[Float64Array, unknown[]]")]
    pub fn get(mut self, targets: Option<Vec<f64>>, overlapping: bool) -> Result<Array, JsValue> {
        let node = self.single_sync()?;
        let targets = Self::targets(targets)?;
        let result = node.collect_flex_ids(targets, overlapping, &self.failure);
        Ok(encode_entries(self.finish(result)?.into_iter()))
    }

    #[wasm_bindgen(js_name = toMap)]
    pub fn to_map(mut self) -> Result<SpatialIdMap, JsValue> {
        let result = self.single_sync()?.collect_map(&self.failure);
        self.finish(result).map(SpatialIdMap)
    }

    #[wasm_bindgen(js_name = toSet)]
    pub fn to_set(mut self) -> Result<SpatialIdSet, JsValue> {
        let result = self.single_sync()?.collect_set();
        self.finish(result).map(SpatialIdSet)
    }

    /// [`get`](Self::get) と同じだが、どちらの読み方の Query も評価できる。
    ///
    /// 非同期の評価は RangeId で返すので、同じ領域を表す FlexId に直して返す。
    /// `signal` が中断されると、`signal.reason` で reject する。
    #[wasm_bindgen(js_name = getAsync, unchecked_return_type = "[Float64Array, unknown[]]")]
    pub async fn get_async(
        mut self,
        targets: Option<Vec<f64>>,
        overlapping: bool,
        signal: Option<AbortSignal>,
    ) -> Result<Array, JsValue> {
        let targets = Self::targets(targets)?;
        let entry = self.single()?;
        let result: Result<Vec<(RangeId, Value)>, _> = Abort::run(signal, async {
            with_entry!(entry, n => n.collect_values(targets, overlapping, &self.failure).await)
        })
        .await?;
        let entries = self.finish(result)?;
        Ok(encode_entries(entries.into_iter().flat_map(
            |(range, value)| {
                range
                    .flex_ids()
                    .map(move |flex| (flex, value.clone()))
                    .collect::<Vec<_>>()
            },
        )))
    }

    #[wasm_bindgen(js_name = toMapAsync)]
    pub async fn to_map_async(
        mut self,
        signal: Option<AbortSignal>,
    ) -> Result<SpatialIdMap, JsValue> {
        let entry = self.single()?;
        let result: Result<InnerMap<Value>, _> = Abort::run(signal, async {
            with_entry!(entry, n => n.collect_values(vec![RangeId::WHOLE], false, &self.failure).await)
        })
        .await?;
        self.finish(result).map(SpatialIdMap)
    }

    #[wasm_bindgen(js_name = toSetAsync)]
    pub async fn to_set_async(
        mut self,
        signal: Option<AbortSignal>,
    ) -> Result<SpatialIdSet, JsValue> {
        let entry = self.single()?;
        let result = Abort::run(signal, async {
            with_entry!(entry, n => n.collect_set_async().await)
        })
        .await?;
        self.finish(result).map(SpatialIdSet)
    }
}

fn is_int_type(ty: &ValueType) -> bool {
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

fn compile_for_js(
    expr: &str,
    ty: Option<ValueType>,
    expected: Option<&ValueType>,
) -> Result<(CompiledExpr, ValueType), JsError> {
    if let Some(ty) = ty {
        let compiled = CompiledExpr::compile(expr, ty.clone(), expected)
            .map_err(|e| JsError::new(&e.to_string()))?;
        return Ok((compiled, ty));
    }
    let mut first_err = None;
    for candidate in [ValueType::Int64, ValueType::String, ValueType::Boolean] {
        match CompiledExpr::compile(expr, candidate.clone(), expected) {
            Ok(compiled) => return Ok((compiled, candidate)),
            Err(e) if first_err.is_none() => first_err = Some(e),
            Err(_) => {}
        }
    }
    Err(JsError::new(
        &first_err
            .expect("候補が3つあるため必ずエラーが入る")
            .to_string(),
    ))
}

trait ExprIO: SafeValue + 'static {
    fn to_expr(&self, ty: &ValueType) -> Result<ExprValue, JsErrorKind>;
    fn from_expr(v: ExprValue, ty: &ValueType) -> Result<Self, JsErrorKind>;
}

impl ExprIO for i64 {
    fn to_expr(&self, ty: &ValueType) -> Result<ExprValue, JsErrorKind> {
        ExprValue::from_int_literal(i128::from(*self), ty).ok_or(JsErrorKind::Range(
            "a query value is out of range for the expected integer type",
        ))
    }

    fn from_expr(v: ExprValue, _ty: &ValueType) -> Result<Self, JsErrorKind> {
        v.as_i128()
            .and_then(|n| i64::try_from(n).ok())
            .filter(|n| Value::int(*n).is_some())
            .ok_or(JsErrorKind::Range(
                "a query value exceeds the safe integer range",
            ))
    }
}

impl ExprIO for Value {
    fn to_expr(&self, ty: &ValueType) -> Result<ExprValue, JsErrorKind> {
        self.to_expr_value_as(ty)
    }

    fn from_expr(v: ExprValue, ty: &ValueType) -> Result<Self, JsErrorKind> {
        Value::from_expr_value(v, ty)
    }
}

struct ExprAdapter<In: SafeValue + 'static, Out: SafeValue + 'static, M: ReadMode> {
    query: Inner<In, M>,
    expr: CompiledExpr,
    input_ty: ValueType,
    failure: Failure,
    filter_only: bool,
    _out: std::marker::PhantomData<fn() -> Out>,
}

impl<In: ExprIO, Out: ExprIO, M: ReadMode> ExprAdapter<In, Out, M> {
    fn new(
        query: Inner<In, M>,
        expr: CompiledExpr,
        input_ty: ValueType,
        failure: Failure,
        filter_only: bool,
    ) -> Self {
        Self {
            query,
            expr,
            input_ty,
            failure,
            filter_only,
            _out: std::marker::PhantomData,
        }
    }

    fn apply(&self, id: FlexId, v: In) -> Result<Option<(FlexId, Out)>, spatial_id::Error> {
        let input = match v.to_expr(&self.input_ty) {
            Ok(val) => val,
            Err(kind) => return Err(self.failure.fail(kind).into()),
        };
        let evaluated = self.expr.eval(&input);
        if self.filter_only {
            return match evaluated {
                ExprValue::Bool(true) => match Out::from_expr(input, &self.input_ty) {
                    Ok(out) => Ok(Some((id, out))),
                    Err(kind) => Err(self.failure.fail(kind).into()),
                },
                ExprValue::Bool(false) => Ok(None),
                _ => unreachable!("filter 式は bool を返す"),
            };
        }
        match Out::from_expr(evaluated, self.expr.output_type()) {
            Ok(out) => Ok(Some((id, out))),
            Err(kind) => Err(self.failure.fail(kind).into()),
        }
    }
}

impl<In: ExprIO, Out: ExprIO, M: ReadMode> Source for ExprAdapter<In, Out, M> {
    type Value = Out;
    type Mode = M;

    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, Out> {
        use futures_util::StreamExt;
        let stream = self.query.get_overlapping(targets).flat_map(move |item| {
            let items: Vec<Result<(FlexId, Out), spatial_id::Error>> = match item {
                Ok((range, v)) => range
                    .flex_ids()
                    .filter_map(|id| self.apply(id, v.clone()).transpose())
                    .collect(),
                Err(e) => vec![Err(e)],
            };
            futures_util::stream::iter(items)
        });
        Box::pin(stream)
    }
}

impl<In: ExprIO, Out: ExprIO> SyncSource for ExprAdapter<In, Out, ReadSync> {
    fn read<'a>(&'a self, targets: &[RangeId]) -> Result<QueryIter<'a, Out>, spatial_id::Error> {
        let items: Vec<Result<(FlexId, Out), spatial_id::Error>> = self
            .query
            .get_overlapping(targets)
            .flex_ids()
            .filter_map(|item| match item {
                Ok((id, v)) => self.apply(id, v).transpose(),
                Err(e) => Some(Err(e)),
            })
            .collect();
        Ok(QueryIter::from_ordered(items.into_iter()))
    }
}
