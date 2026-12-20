//! spatial-id の [`QueryPlan`] を JS から評価する薄いブリッジ。
//!
//! 演算木の解析・型モードの切り替え・実行はすべて `spatial_id::query::plan::QueryPlan` に委譲する。

use crate::codec::{decode_all, encode_entries};
use crate::http::{HttpSpatialIdMap, RemoteMap};
use crate::map::SpatialIdMap;
use crate::set::SpatialIdSet;
use crate::value::{Failure, Value, check_safe};
use futures_util::TryStreamExt;
use futures_util::future::{AbortHandle, Abortable, Aborted};
use js_sys::{Array, TypeError};
use spatial_id::collection::ValueType;
use spatial_id::collection::mem::{SpatialIdMap as InnerMap, SpatialIdSet as InnerSet};
use spatial_id::query::plan::QueryPlan;
use spatial_id::query::{
    Query as Inner, QueryError, QueryOutput, ReadAsync, ReadMode, ReadSync, Source,
};
use spatial_id::{FlexId, RangeId};
use std::collections::HashMap;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use web_sys::AbortSignal;

enum SourceEntry {
    Sync(InnerMap<Value>),
    Async(Arc<dyn RemoteMap>),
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

#[wasm_bindgen]
pub struct Query {
    plan: QueryPlan,
    sources: HashMap<String, SourceEntry>,
    failure: Failure,
}

impl Query {
    fn compile_sync(&self) -> Result<Inner<Value, ReadSync>, spatial_id::Error> {
        self.plan
            .compile::<ReadSync>(&|name| match self.sources.get(name) {
                Some(SourceEntry::Sync(map)) => Ok(map.clone().query()),
                Some(SourceEntry::Async(_)) => Err(QueryError::InvalidParameter(
                    "the query reads an HTTP collection and can only be evaluated asynchronously",
                )
                .into()),
                None => Err(QueryError::InvalidPlan(format!("unbound input: {name}")).into()),
            })
    }

    fn compile_async(&self) -> Result<Inner<Value, ReadAsync>, spatial_id::Error> {
        self.plan
            .compile::<ReadAsync>(&|name| match self.sources.get(name) {
                Some(SourceEntry::Sync(map)) => Ok(map.clone().query().into_async()),
                Some(SourceEntry::Async(remote)) => Ok(remote.clone().query_js(&self.failure)),
                None => Err(QueryError::InvalidPlan(format!("unbound input: {name}")).into()),
            })
    }

    fn output<'a, M: ReadMode>(
        query: &'a Inner<Value, M>,
        targets: Vec<RangeId>,
        overlapping: bool,
    ) -> QueryOutput<'a, Value, M> {
        if overlapping {
            query.get_overlapping(targets)
        } else {
            query.get(targets)
        }
    }

    fn targets(targets: Option<Vec<f64>>) -> Result<Vec<RangeId>, JsError> {
        match targets {
            Some(ids) => decode_all(&ids),
            None => Ok(vec![RangeId::WHOLE]),
        }
    }

    fn check_item<I>(&self, item: (I, Value)) -> Result<(I, Value), spatial_id::Error> {
        let (id, value) = item;
        let value = check_safe(value).map_err(|e| self.failure.fail(e))?;
        Ok((id, value))
    }

    fn map_error(e: spatial_id::Error) -> JsValue {
        match e {
            spatial_id::Error::Query(QueryError::TypeMismatch(msg)) => TypeError::new(msg).into(),
            other => JsError::new(&other.to_string()).into(),
        }
    }

    /// 評価中に覚えた JS 側の失敗や型エラーを適切な JS の例外へ直す。
    fn finish<T>(&self, result: Result<T, spatial_id::Error>) -> Result<T, JsValue> {
        if let Some(error) = self.failure.take() {
            return Err(error);
        }
        result.map_err(Self::map_error)
    }

    fn value_type_to_js(value_type: ValueType) -> JsValue {
        match value_type {
            ValueType::Enum(variants) => variants
                .into_iter()
                .map(JsValue::from)
                .collect::<Array>()
                .into(),
            other => JsValue::from_str(&other.to_string()),
        }
    }
}

#[wasm_bindgen]
impl Query {
    #[wasm_bindgen(constructor)]
    pub fn new(plan_json: &str) -> Result<Query, JsValue> {
        let plan =
            QueryPlan::__from_raw_json(plan_json).map_err(|e| JsError::new(&e.to_string()))?;
        Ok(Self {
            plan,
            sources: HashMap::new(),
            failure: Failure::default(),
        })
    }

    /// 版付きの JSON `json` の版と型を検証する。
    #[wasm_bindgen(js_name = validatePlan)]
    pub fn validate_plan(json: &str) -> Result<(), JsValue> {
        QueryPlan::from_json(json)
            .map(drop)
            .map_err(Self::map_error)
    }

    /// `plan_json` の型を検証し、出力の値の型を返す。列挙型はバリアントの名前の配列、それ以外は型名の文字列で返す。
    #[wasm_bindgen(js_name = outputTypeOf, unchecked_return_type = "string | string[]")]
    pub fn output_type_of(plan_json: &str) -> Result<JsValue, JsValue> {
        let plan = QueryPlan::__from_raw_json(plan_json).map_err(Self::map_error)?;
        Ok(Self::value_type_to_js(
            plan.output_type().map_err(Self::map_error)?,
        ))
    }

    /// `plan_json` の入力の名前と値の型の組を、名前の順に返す。
    #[wasm_bindgen(js_name = inputsOf, unchecked_return_type = "[string, string | string[]][]")]
    pub fn inputs_of(plan_json: &str) -> Result<Array, JsValue> {
        let plan = QueryPlan::__from_raw_json(plan_json).map_err(Self::map_error)?;
        Ok(plan
            .inputs()
            .map_err(Self::map_error)?
            .into_iter()
            .map(|(name, vt)| Array::of2(&JsValue::from(name), &Self::value_type_to_js(vt)))
            .collect())
    }

    #[wasm_bindgen(js_name = bindMap)]
    pub fn bind_map(&mut self, name: String, map: &SpatialIdMap) {
        // 木の節は参照カウントで共有されるので、複製は根だけで済む
        self.sources.insert(name, SourceEntry::Sync(map.0.clone()));
    }

    #[wasm_bindgen(js_name = bindHttpMap)]
    pub fn bind_http_map(&mut self, name: String, map: &HttpSpatialIdMap) {
        self.sources.insert(name, SourceEntry::Async(map.remote()));
    }

    pub fn validate(self) -> Result<(), JsValue> {
        let result = self.compile_async().and_then(|q| q.validate());
        self.finish(result)
    }

    /// `targets` の中にある部分を `[FlexId の数値列, 値の配列]` で返す。`targets` を省くと全体を返す。
    ///
    /// `overlapping` のとき `targets` で切り取らない。
    #[wasm_bindgen(unchecked_return_type = "[Float64Array, unknown[]]")]
    pub fn get(self, targets: Option<Vec<f64>>, overlapping: bool) -> Result<Array, JsValue> {
        let targets = Self::targets(targets)?;
        let result: Result<Vec<(FlexId, Value)>, _> = self.compile_sync().and_then(|q| {
            Self::output(&q, targets, overlapping)
                .flex_ids()
                .map(|r| r.and_then(|item| self.check_item(item)))
                .collect()
        });
        Ok(encode_entries(self.finish(result)?.into_iter()))
    }

    #[wasm_bindgen(js_name = toMap)]
    pub fn to_map(self) -> Result<SpatialIdMap, JsValue> {
        let result: Result<InnerMap<Value>, _> = self.compile_sync().and_then(|q| {
            q.get(..)
                .map(|r| r.and_then(|item| self.check_item(item)))
                .collect()
        });
        self.finish(result).map(SpatialIdMap)
    }

    #[wasm_bindgen(js_name = toSet)]
    pub fn to_set(self) -> Result<SpatialIdSet, JsValue> {
        let result: Result<InnerSet, _> = self
            .compile_sync()
            .and_then(|q| q.get(..).map(|r| r.map(|(id, _)| id)).collect());
        self.finish(result).map(SpatialIdSet)
    }

    /// [`get`](Self::get) と同じだが、どちらの読み方の Query も評価できる。
    ///
    /// 非同期の評価は RangeId で返すので、同じ領域を表す FlexId に直して返す。
    /// `signal` が中断されると、`signal.reason` で reject する。
    #[wasm_bindgen(js_name = getAsync, unchecked_return_type = "[Float64Array, unknown[]]")]
    pub async fn get_async(
        self,
        targets: Option<Vec<f64>>,
        overlapping: bool,
        signal: Option<AbortSignal>,
    ) -> Result<Array, JsValue> {
        let targets = Self::targets(targets)?;
        let result: Result<Vec<(RangeId, Value)>, _> = Abort::run(signal, async {
            let q = self.compile_async()?;
            futures_util::StreamExt::map(Self::output(&q, targets, overlapping), |r| {
                r.and_then(|item| self.check_item(item))
            })
            .try_collect()
            .await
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
    pub async fn to_map_async(self, signal: Option<AbortSignal>) -> Result<SpatialIdMap, JsValue> {
        let result: Result<InnerMap<Value>, _> = Abort::run(signal, async {
            let q = self.compile_async()?;
            futures_util::StreamExt::map(Self::output(&q, vec![RangeId::WHOLE], false), |r| {
                r.and_then(|item| self.check_item(item))
            })
            .try_collect()
            .await
        })
        .await?;
        self.finish(result).map(SpatialIdMap)
    }

    #[wasm_bindgen(js_name = toSetAsync)]
    pub async fn to_set_async(self, signal: Option<AbortSignal>) -> Result<SpatialIdSet, JsValue> {
        let result: Result<InnerSet, _> = Abort::run(signal, async {
            let q = self.compile_async()?;
            Self::output(&q, vec![RangeId::WHOLE], false)
                .map_ok(|(id, _)| id)
                .try_collect()
                .await
        })
        .await?;
        self.finish(result).map(SpatialIdSet)
    }
}
