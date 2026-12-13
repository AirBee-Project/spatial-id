//! spatial-id の HTTP で読むコレクションを JS から使えるようにする。
//!
//! 読み出しはすべて Promise を返す。開いたコレクションは `Arc` で持ち、読み出し中の Promise と共有する。

use crate::codec::{Encode, decode, decode_intervals, encode_entries, to_js_error};
use crate::value::{Failure, JsErrorKind, Value};
use futures_util::StreamExt;
use futures_util::future::{FutureExt, LocalBoxFuture};
use js_sys::{Array, Promise, TypeError};
use spatial_id::RangeId;
use spatial_id::collection::{DiskValue, ValueType, http};
use spatial_id::query::{Query as Inner, QueryStream, ReadAsync, SafeValue, Source};
use spatial_id::time::AllowedIntervals;
use std::marker::PhantomData;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::future_to_promise;

/// ファイルの値を JS の値に直す方法。値の型を開くときにしか決められないので、値として持つ。
trait Decode: Send + Sync + 'static {
    /// ファイルから読む Rust の型。
    type Disk: DiskValue + SafeValue + 'static;

    fn value_type(&self) -> ValueType;

    fn to_value(&self, value: Self::Disk) -> Result<Value, JsErrorKind>;

    fn to_int(&self, value: Self::Disk) -> Result<i64, JsErrorKind> {
        match self.to_value(value)? {
            Value::Int(n) => Ok(n),
            _ => Err(JsErrorKind::Type(
                "a numeric query value must be an integer",
            )),
        }
    }

    /// `[ID の数値列, 値の配列]` を返す。
    fn encode_entries(
        &self,
        entries: impl Iterator<Item = (impl Encode, Self::Disk)>,
    ) -> Result<Array, JsValue> {
        let entries = entries
            .map(|(id, value)| Ok((id, self.to_value(value)?)))
            .collect::<Result<Vec<_>, JsErrorKind>>()?;
        Ok(encode_entries(entries.into_iter()))
    }
}

// EnumNames だけ実行時に名前一覧を持つため、プリミティブ側は PhantomData に実装して Remote<D> で統一する
macro_rules! integer_decode {
    ($($t:ty),*) => {$(
        impl Decode for PhantomData<$t> {
            type Disk = $t;

            fn value_type(&self) -> ValueType {
                <$t>::value_type()
            }

            fn to_value(&self, value: $t) -> Result<Value, JsErrorKind> {
                i64::try_from(value)
                    .ok()
                    .and_then(Value::int)
                    .ok_or(JsErrorKind::Range("a value exceeds the safe integer range"))
            }
        }
    )*};
}

integer_decode!(u8, u16, u32, u64, i8, i16, i32, i64);

impl Decode for PhantomData<()> {
    type Disk = ();

    fn value_type(&self) -> ValueType {
        ValueType::Empty
    }

    fn to_value(&self, (): ()) -> Result<Value, JsErrorKind> {
        Ok(Value::Empty)
    }
}

impl Decode for PhantomData<bool> {
    type Disk = bool;

    fn value_type(&self) -> ValueType {
        ValueType::Boolean
    }

    fn to_value(&self, value: bool) -> Result<Value, JsErrorKind> {
        Ok(Value::Bool(value))
    }
}

impl Decode for PhantomData<String> {
    type Disk = String;

    fn value_type(&self) -> ValueType {
        ValueType::String
    }

    fn to_value(&self, value: String) -> Result<Value, JsErrorKind> {
        Ok(Value::String(Arc::from(value)))
    }
}

/// 列挙型のバリアントの名前を番号の順に並べたもの。番号で読んだ値を名前の文字列に直す。
#[derive(Clone)]
struct EnumNames(Arc<[Arc<str>]>);

impl Decode for EnumNames {
    type Disk = u8;

    fn value_type(&self) -> ValueType {
        ValueType::Enum(self.0.iter().map(|s| s.to_string()).collect())
    }

    fn to_value(&self, index: u8) -> Result<Value, JsErrorKind> {
        // 範囲外の番号は spatial_id 側の ValueCodec::decode が Corrupt で弾く
        Ok(Value::String(self.0[usize::from(index)].clone()))
    }
}

/// 開いた [`http::SpatialIdMap`] と、その値の直し方。
struct Remote<D: Decode> {
    map: http::SpatialIdMap<D::Disk>,
    decode: D,
}

/// 開いたコレクションを、JS の [`Value`] として Query の入力にする。
struct SharedJs<D: Decode>(Arc<Remote<D>>, Failure);

impl<D: Decode> Source for SharedJs<D> {
    type Value = Value;
    type Mode = ReadAsync;

    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, Value> {
        Box::pin(self.0.map.read_async(targets).map(|item| {
            item.and_then(|(id, value)| {
                let value = self.0.decode.to_value(value).map_err(|e| self.1.fail(e))?;
                Ok((id, value))
            })
        }))
    }
}

/// 開いたコレクションを、数値演算用の `i64` として Query の入力にする。
struct SharedInt<D: Decode>(Arc<Remote<D>>, Failure);

impl<D: Decode> Source for SharedInt<D> {
    type Value = i64;
    type Mode = ReadAsync;

    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, i64> {
        Box::pin(self.0.map.read_async(targets).map(|item| {
            item.and_then(|(id, value)| {
                let value = self.0.decode.to_int(value).map_err(|e| self.1.fail(e))?;
                Ok((id, value))
            })
        }))
    }
}

/// 値の型を消した [`Remote`]。値の型はファイルを開くときにしか決まらない。
///
/// 返す Future が `'static` になるよう、`Arc` で受け取る。
pub(crate) trait RemoteMap: Send + Sync {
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

    fn value_type(&self) -> ValueType;

    fn query_js(self: Arc<Self>, failure: &Failure) -> Inner<Value, ReadAsync>;

    fn query_int(self: Arc<Self>, failure: &Failure) -> Inner<i64, ReadAsync>;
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

    fn value_type(&self) -> ValueType {
        self.decode.value_type()
    }

    fn query_js(self: Arc<Self>, failure: &Failure) -> Inner<Value, ReadAsync> {
        SharedJs(self, failure.clone()).query()
    }

    fn query_int(self: Arc<Self>, failure: &Failure) -> Inner<i64, ReadAsync> {
        SharedInt(self, failure.clone()).query()
    }
}

/// 値は開くときに指定した型で読み、JS のプリミティブで返す。
#[wasm_bindgen]
pub struct HttpSpatialIdMap(Arc<dyn RemoteMap>);

impl HttpSpatialIdMap {
    pub(crate) fn remote(&self) -> Arc<dyn RemoteMap> {
        self.0.clone()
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
            V: DiskValue + SafeValue + 'static,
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

    /// 列挙型のファイルを開き、値をバリアントの名前の文字列で返す。
    #[wasm_bindgen(js_name = openEnum)]
    pub async fn open_enum(
        url: String,
        variants: Vec<String>,
    ) -> Result<HttpSpatialIdMap, JsValue> {
        let map = http::SpatialIdMap::__open_enum(url, variants.clone())
            .await
            .map_err(to_js_error)?;
        let names = variants
            .into_iter()
            .map(|name| Arc::from(name.as_str()))
            .collect();
        Ok(Self(Arc::new(Remote {
            map,
            decode: EnumNames(names),
        })))
    }

    /// ファイルに記録されている値の型だけを読む。列挙型はバリアントの名前の配列、それ以外は型名の文字列を返す。
    #[wasm_bindgen(js_name = valueType)]
    pub async fn value_type(url: String) -> Result<JsValue, JsValue> {
        let value_type = ValueType::from_http(url).await.map_err(to_js_error)?;
        Ok(match value_type {
            ValueType::Enum(variants) => variants
                .into_iter()
                .map(JsValue::from)
                .collect::<Array>()
                .into(),
            other => JsValue::from_str(&other.to_string()),
        })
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
