//! spatial-id の HTTP で読むコレクションを JS から使えるようにする。
//!
//! 読み出しはすべて Promise を返す。開いたコレクションは `Arc` で持ち、読み出し中の Promise と共有する。

use crate::codec::{Encode, decode, decode_intervals, encode_entries, encode_ids, to_js_error};
use crate::query::QueryNode;
use crate::value::{Failure, Value};
use futures_util::future::{FutureExt, LocalBoxFuture};
use js_sys::{Array, Float64Array, Promise, RangeError, TypeError};
use spatial_id::collection::{SpatialIdIter, http};
use spatial_id::query::{Query as Inner, QueryStream, ReadAsync, SafeValue, Source};
use spatial_id::time::AllowedIntervals;
use spatial_id::{FlexId, RangeId, StorageError};
use std::marker::PhantomData;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::future_to_promise;

/// ファイルの値を JS の値に直す方法。値の型を開くときにしか決められないので、値として持つ。
trait Decode: Send + Sync + 'static {
    /// ファイルから読む Rust の型。
    type Disk: http::DiskValue + SafeValue + 'static;

    fn to_value(&self, value: Self::Disk) -> Result<Value, JsValue>;

    /// 値を JS の Query の値の型に直す。整数は数値の演算に使えるよう `i64` で持つ。
    fn to_node(
        &self,
        query: Inner<Self::Disk, ReadAsync>,
        failure: &Failure,
    ) -> QueryNode<ReadAsync>;

    /// `[ID の数値列, 値の配列]` を返す。
    fn encode_entries(
        &self,
        entries: impl Iterator<Item = (impl Encode, Self::Disk)>,
    ) -> Result<Array, JsValue> {
        let entries = entries
            .map(|(id, value)| Ok((id, self.to_value(value)?)))
            .collect::<Result<Vec<_>, JsValue>>()?;
        Ok(encode_entries(entries.into_iter()))
    }
}

// JS のプリミティブで表せる型は、型だけで直し方が決まる
macro_rules! integer_decode {
    ($($t:ty),*) => {$(
        impl Decode for PhantomData<$t> {
            type Disk = $t;

            fn to_value(&self, value: $t) -> Result<Value, JsValue> {
                i64::try_from(value)
                    .ok()
                    .and_then(Value::int)
                    .ok_or_else(|| RangeError::new("a value exceeds the safe integer range").into())
            }

            fn to_node(&self, query: Inner<$t, ReadAsync>, failure: &Failure) -> QueryNode<ReadAsync> {
                let failure = failure.clone();
                QueryNode::Int(query.try_filter_map(move |_, v: $t| {
                    i64::try_from(v).map(Some).map_err(|_| {
                        failure.fail(RangeError::new("a query value exceeds the safe integer range").into())
                    })
                }))
            }
        }
    )*};
}

integer_decode!(u8, u16, u32, u64, i8, i16, i32, i64);

impl Decode for PhantomData<()> {
    type Disk = ();

    fn to_value(&self, (): ()) -> Result<Value, JsValue> {
        Ok(Value::Empty)
    }

    fn to_node(&self, query: Inner<(), ReadAsync>, _: &Failure) -> QueryNode<ReadAsync> {
        QueryNode::Js(query.map_values(|()| Value::Empty))
    }
}

impl Decode for PhantomData<bool> {
    type Disk = bool;

    fn to_value(&self, value: bool) -> Result<Value, JsValue> {
        Ok(Value::Bool(value))
    }

    fn to_node(&self, query: Inner<bool, ReadAsync>, _: &Failure) -> QueryNode<ReadAsync> {
        QueryNode::Js(query.map_values(Value::Bool))
    }
}

impl Decode for PhantomData<String> {
    type Disk = String;

    fn to_value(&self, value: String) -> Result<Value, JsValue> {
        Ok(Value::String(Arc::from(value)))
    }

    fn to_node(&self, query: Inner<String, ReadAsync>, _: &Failure) -> QueryNode<ReadAsync> {
        QueryNode::Js(query.map_values(|s| Value::String(Arc::from(s))))
    }
}

/// 列挙型のバリアントの名前を番号の順に並べたもの。番号で読んだ値を名前の文字列に直す。
#[derive(Clone)]
struct EnumNames(Arc<[Arc<str>]>);

impl EnumNames {
    /// 番号 `index` の名前。一覧より大きい番号はファイルが壊れているのでエラーにする。
    fn name(&self, index: u8) -> Result<Value, JsValue> {
        self.0
            .get(usize::from(index))
            .map(|name| Value::String(name.clone()))
            .ok_or_else(|| to_js_error(StorageError::Corrupt.into()).into())
    }
}

impl Decode for EnumNames {
    type Disk = u8;

    fn to_value(&self, index: u8) -> Result<Value, JsValue> {
        self.name(index)
    }

    fn to_node(&self, query: Inner<u8, ReadAsync>, failure: &Failure) -> QueryNode<ReadAsync> {
        let (names, failure) = (self.clone(), failure.clone());
        QueryNode::Js(query.try_filter_map(move |_, index| {
            names.name(index).map(Some).map_err(|e| failure.fail(e))
        }))
    }
}

/// 開いた [`http::SpatialIdMap`] と、その値の直し方。
struct Remote<D: Decode> {
    map: http::SpatialIdMap<D::Disk>,
    decode: D,
}

/// 開いたコレクションを、JS 側のオブジェクトと共有したまま Query の入力にする。
struct Shared<D: Decode>(Arc<Remote<D>>);

impl<D: Decode> Source for Shared<D> {
    type Value = D::Disk;
    type Mode = ReadAsync;

    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, D::Disk> {
        self.0.map.read_async(targets)
    }
}

/// 値の型を消した [`Remote`]。値の型はファイルを開くときにしか決まらない。
///
/// 返す Future が `'static` になるよう、`Arc` で受け取る。
trait RemoteMap {
    fn fetch(
        self: Arc<Self>,
        id: RangeId,
        overlapping: bool,
    ) -> LocalBoxFuture<'static, Result<Array, JsValue>>;

    fn fetch_time_ranges(
        self: Arc<Self>,
        intervals: Option<AllowedIntervals>,
        flat: bool,
    ) -> LocalBoxFuture<'static, Result<Array, JsValue>>;

    fn fetch_count(self: Arc<Self>) -> LocalBoxFuture<'static, Result<usize, JsValue>>;

    fn is_empty(&self) -> bool;

    fn node(self: Arc<Self>, failure: &Failure) -> QueryNode<ReadAsync>;
}

impl<D: Decode> RemoteMap for Remote<D> {
    fn fetch(
        self: Arc<Self>,
        id: RangeId,
        overlapping: bool,
    ) -> LocalBoxFuture<'static, Result<Array, JsValue>> {
        async move {
            let found = if overlapping {
                self.map.get_overlapping(id).await
            } else {
                self.map.get(id).await
            }
            .map_err(to_js_error)?;
            self.decode.encode_entries(found.flex_ids())
        }
        .boxed_local()
    }

    fn fetch_time_ranges(
        self: Arc<Self>,
        intervals: Option<AllowedIntervals>,
        flat: bool,
    ) -> LocalBoxFuture<'static, Result<Array, JsValue>> {
        async move {
            let intervals = intervals.as_ref();
            if flat {
                let ids = self.map.flat_single_ids(intervals).await;
                self.decode.encode_entries(ids.map_err(to_js_error)?)
            } else {
                let ranges = self.map.reconstructed_time_ranges(intervals).await;
                self.decode.encode_entries(ranges.map_err(to_js_error)?)
            }
        }
        .boxed_local()
    }

    fn fetch_count(self: Arc<Self>) -> LocalBoxFuture<'static, Result<usize, JsValue>> {
        async move { Ok(self.map.count().await.map_err(to_js_error)?) }.boxed_local()
    }

    fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    fn node(self: Arc<Self>, failure: &Failure) -> QueryNode<ReadAsync> {
        let query = Shared(self.clone()).query();
        self.decode.to_node(query, failure)
    }
}

/// 値は開くときに指定した型で読み、JS のプリミティブで返す。
#[wasm_bindgen]
pub struct HttpSpatialIdMap(Arc<dyn RemoteMap>);

impl HttpSpatialIdMap {
    pub(crate) fn node(&self, failure: &Failure) -> QueryNode<ReadAsync> {
        self.0.clone().node(failure)
    }

    fn fetch(&self, id: &[f64], overlapping: bool) -> Result<Promise, JsError> {
        let entries = self.0.clone().fetch(decode(id)?, overlapping);
        Ok(future_to_promise(entries.map(|r| r.map(JsValue::from))))
    }

    fn fetch_time_ranges(
        &self,
        allowed_intervals: Option<Vec<f64>>,
        flat: bool,
    ) -> Result<Promise, JsError> {
        let intervals = decode_intervals(allowed_intervals)?;
        let entries = self.0.clone().fetch_time_ranges(intervals, flat);
        Ok(future_to_promise(entries.map(|r| r.map(JsValue::from))))
    }
}

#[wasm_bindgen]
impl HttpSpatialIdMap {
    /// `valueType` はファイルに記録した値の型名（`empty`、`uint8`〜`uint64`、`int8`〜`int64`、`boolean`、`string`）。
    pub async fn open(url: String, value_type: String) -> Result<HttpSpatialIdMap, JsValue> {
        async fn open<V>(url: String) -> Result<Arc<dyn RemoteMap>, JsValue>
        where
            V: http::DiskValue + SafeValue + 'static,
            PhantomData<V>: Decode<Disk = V>,
        {
            let map = http::SpatialIdMap::open(url).await.map_err(to_js_error)?;
            Ok(Arc::new(Remote {
                map,
                decode: PhantomData::<V>,
            }))
        }
        let inner = match value_type.as_str() {
            "empty" => open::<()>(url).await,
            "uint8" => open::<u8>(url).await,
            "uint16" => open::<u16>(url).await,
            "uint32" => open::<u32>(url).await,
            "uint64" => open::<u64>(url).await,
            "int8" => open::<i8>(url).await,
            "int16" => open::<i16>(url).await,
            "int32" => open::<i32>(url).await,
            "int64" => open::<i64>(url).await,
            "boolean" => open::<bool>(url).await,
            "string" => open::<String>(url).await,
            _ => Err(TypeError::new(&format!("unknown value type: {value_type}")).into()),
        }?;
        Ok(Self(inner))
    }

    /// バリアントの名前が `variants` のファイルを開き、値をバリアントの名前の文字列で返す。
    #[wasm_bindgen(js_name = openEnum)]
    pub async fn open_enum(
        url: String,
        variants: Vec<String>,
    ) -> Result<HttpSpatialIdMap, JsValue> {
        let names = variants
            .iter()
            .map(|name| Arc::from(name.as_str()))
            .collect();
        let map = http::SpatialIdMap::open_enum(url, variants)
            .await
            .map_err(to_js_error)?;
        Ok(Self(Arc::new(Remote {
            map,
            decode: EnumNames(names),
        })))
    }

    #[wasm_bindgen(unchecked_return_type = "Promise<[Float64Array, unknown[]]>")]
    pub fn get(&self, id: &[f64]) -> Result<Promise, JsError> {
        self.fetch(id, false)
    }

    #[wasm_bindgen(
        js_name = getOverlapping,
        unchecked_return_type = "Promise<[Float64Array, unknown[]]>"
    )]
    pub fn get_overlapping(&self, id: &[f64]) -> Result<Promise, JsError> {
        self.fetch(id, true)
    }

    #[wasm_bindgen(
        js_name = reconstructedTimeRanges,
        unchecked_return_type = "Promise<[Float64Array, unknown[]]>"
    )]
    pub fn reconstructed_time_ranges(
        &self,
        allowed_intervals: Option<Vec<f64>>,
    ) -> Result<Promise, JsError> {
        self.fetch_time_ranges(allowed_intervals, false)
    }

    #[wasm_bindgen(
        js_name = flatSingleIds,
        unchecked_return_type = "Promise<[Float64Array, unknown[]]>"
    )]
    pub fn flat_single_ids(&self, allowed_intervals: Option<Vec<f64>>) -> Result<Promise, JsError> {
        self.fetch_time_ranges(allowed_intervals, true)
    }

    #[wasm_bindgen(unchecked_return_type = "Promise<number>")]
    pub fn count(&self) -> Promise {
        let count = self.0.clone().fetch_count();
        future_to_promise(count.map(|r| r.map(|n| JsValue::from(n as f64))))
    }

    #[wasm_bindgen(js_name = isEmpty)]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[wasm_bindgen]
pub struct HttpSpatialIdSet(Arc<http::SpatialIdSet>);

impl HttpSpatialIdSet {
    fn encode(found: SpatialIdIter<impl Iterator<Item = FlexId>>) -> Float64Array {
        Float64Array::from(encode_ids(found.flex_ids()).as_slice())
    }

    fn fetch(&self, id: &[f64], overlapping: bool) -> Result<Promise, JsError> {
        let (set, id) = (self.0.clone(), decode(id)?);
        Ok(future_to_promise(async move {
            let ids = if overlapping {
                Self::encode(set.get_overlapping(id).await.map_err(to_js_error)?)
            } else {
                Self::encode(set.get(id).await.map_err(to_js_error)?)
            };
            Ok(ids.into())
        }))
    }
}

#[wasm_bindgen]
impl HttpSpatialIdSet {
    pub async fn open(url: String) -> Result<HttpSpatialIdSet, JsValue> {
        let set = http::SpatialIdSet::open(url).await.map_err(to_js_error)?;
        Ok(Self(Arc::new(set)))
    }

    #[wasm_bindgen(unchecked_return_type = "Promise<Float64Array>")]
    pub fn get(&self, id: &[f64]) -> Result<Promise, JsError> {
        self.fetch(id, false)
    }

    #[wasm_bindgen(js_name = getOverlapping, unchecked_return_type = "Promise<Float64Array>")]
    pub fn get_overlapping(&self, id: &[f64]) -> Result<Promise, JsError> {
        self.fetch(id, true)
    }

    #[wasm_bindgen(
        js_name = reconstructedTimeRanges,
        unchecked_return_type = "Promise<Float64Array>"
    )]
    pub fn reconstructed_time_ranges(
        &self,
        allowed_intervals: Option<Vec<f64>>,
    ) -> Result<Promise, JsError> {
        let (set, intervals) = (self.0.clone(), decode_intervals(allowed_intervals)?);
        Ok(future_to_promise(async move {
            let ranges = set
                .reconstructed_time_ranges(intervals.as_ref())
                .await
                .map_err(to_js_error)?;
            Ok(Float64Array::from(encode_ids(ranges).as_slice()).into())
        }))
    }

    #[wasm_bindgen(js_name = flatSingleIds, unchecked_return_type = "Promise<Float64Array>")]
    pub fn flat_single_ids(&self, allowed_intervals: Option<Vec<f64>>) -> Result<Promise, JsError> {
        let (set, intervals) = (self.0.clone(), decode_intervals(allowed_intervals)?);
        Ok(future_to_promise(async move {
            let ids = set
                .flat_single_ids(intervals.as_ref())
                .await
                .map_err(to_js_error)?;
            Ok(Float64Array::from(encode_ids(ids).as_slice()).into())
        }))
    }

    #[wasm_bindgen(unchecked_return_type = "Promise<number>")]
    pub fn count(&self) -> Promise {
        let set = self.0.clone();
        future_to_promise(async move {
            let n = set.count().await.map_err(to_js_error)?;
            Ok(JsValue::from(n as f64))
        })
    }

    #[wasm_bindgen(js_name = isEmpty)]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
