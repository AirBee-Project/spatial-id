//! spatial-id の HTTP で読むコレクションを JS から使えるようにする。
//!
//! 読み出しは Promise か、読めた分ずつ Promise で返す [`HttpIter`] を返す。開いたコレクションは `Arc` で持ち、読み出し中の Promise と共有する。

use crate::codec::{Encode, decode, decode_intervals, encode_entries, to_js_error};
use crate::value::{Failure, JsErrorKind, Value};
use futures_channel::mpsc::{self, Receiver, Sender};
use futures_util::future::{FutureExt, LocalBoxFuture};
use futures_util::{SinkExt, Stream, StreamExt};
use js_sys::{Array, Promise, TypeError};
use spatial_id::collection::{DiskValue, ValueType, http};
use spatial_id::query::{Query as Inner, QueryStream, ReadAsync, SafeValue, Source};
use spatial_id::time::AllowedIntervals;
use spatial_id::{Error, RangeId};
use std::cell::RefCell;
use std::marker::PhantomData;
use std::pin::pin;
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{future_to_promise, spawn_local};

/// ファイルの値を JS の値に直す方法。値の型を開くときにしか決められないので、値として持つ。
trait Decode: Send + Sync + 'static {
    /// ファイルから読む Rust の型。
    type Disk: DiskValue + SafeValue + 'static;

    fn to_value(&self, value: Self::Disk) -> Result<Value, JsErrorKind>;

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

            fn to_value(&self, value: $t) -> Result<Value, JsErrorKind> {
                i64::try_from(value)
                    .ok()
                    .and_then(crate::value::safe_int)
                    .ok_or(JsErrorKind::Range("a value exceeds the safe integer range"))
            }
        }
    )*};
}

integer_decode!(u8, u16, u32, u64, i8, i16, i32, i64);

impl Decode for PhantomData<()> {
    type Disk = ();

    fn to_value(&self, (): ()) -> Result<Value, JsErrorKind> {
        Ok(Value::Empty)
    }
}

impl Decode for PhantomData<bool> {
    type Disk = bool;

    fn to_value(&self, value: bool) -> Result<Value, JsErrorKind> {
        Ok(Value::Bool(value))
    }
}

impl Decode for PhantomData<String> {
    type Disk = String;

    fn to_value(&self, value: String) -> Result<Value, JsErrorKind> {
        Ok(Value::String(Arc::from(value)))
    }
}

/// 列挙型のバリアントの名前を番号の順に並べたもの。番号で読んだ値を名前の文字列に直す。
#[derive(Clone)]
struct EnumNames(Arc<[Arc<str>]>);

impl Decode for EnumNames {
    type Disk = u8;

    fn to_value(&self, index: u8) -> Result<Value, JsErrorKind> {
        // 範囲外の番号は spatial_id 側の ValueCodec::decode が Corrupt で弾く
        Ok(Value::String(self.0[usize::from(index)].clone()))
    }
}

/// [`HttpIter`] が JS に渡す `[ID の数値列, 値の配列]` か、読み出しの失敗。
type Batch = Result<Array, JsValue>;

/// 開いた [`http::SpatialIdMap`] と、その値の直し方。
struct Remote<D: Decode> {
    map: http::SpatialIdMap<D::Disk>,
    decode: D,
}

impl<D: Decode> Remote<D> {
    /// JS に1回で渡す要素の数の上限。
    const BATCH: usize = 1024;

    /// `entries` を読めた分ずつ `[ID の数値列, 値の配列]` にして `sender` に送る。
    /// 受け取る側がなくなるか、失敗を送ったら終わる。
    async fn send(
        &self,
        entries: impl Stream<Item = Result<(impl Encode, D::Disk), Error>>,
        mut sender: Sender<Batch>,
    ) {
        let mut batches = pin!(entries.ready_chunks(Self::BATCH));
        while let Some(batch) = batches.next().await {
            let mut read = Vec::with_capacity(batch.len());
            let mut failure = None;
            for entry in batch {
                match entry {
                    Ok(entry) => read.push(entry),
                    Err(e) => {
                        failure = Some(to_js_error(e).into());
                        break;
                    }
                }
            }
            let encoded = self.decode.encode_entries(read.into_iter());
            let stop = encoded.is_err() || failure.is_some();
            if sender.send(encoded).await.is_err() {
                return;
            }
            if let Some(failure) = failure {
                let _ = sender.send(Err(failure)).await;
            }
            if stop {
                return;
            }
        }
    }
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

/// 値の型を消した [`Remote`]。値の型はファイルを開くときにしか決まらない。
///
/// 返す Future が `'static` になるよう、`Arc` で受け取る。
pub(crate) trait RemoteMap: Send + Sync {
    fn fetch(
        self: Arc<Self>,
        id: RangeId,
        overlapping: bool,
    ) -> LocalBoxFuture<'static, Result<Array, JsValue>>;

    /// 全体を読む列を返す。`allowed` を渡すと時間方向に結合する。
    fn iter(self: Arc<Self>, allowed: Option<AllowedIntervals>) -> HttpIter;

    fn fetch_count(self: Arc<Self>) -> LocalBoxFuture<'static, Result<usize, JsValue>>;

    fn is_empty(&self) -> bool;

    fn query_js(self: Arc<Self>, failure: &Failure) -> Inner<Value, ReadAsync>;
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

    fn iter(self: Arc<Self>, allowed: Option<AllowedIntervals>) -> HttpIter {
        // 列は開いたマップを借りるので、マップを持つタスクの中で読み、読んだ分をチャンネルで渡す。
        // 容量 0 なので、JS が次を求めるまで先へは読まない
        let (sender, receiver) = mpsc::channel(0);
        spawn_local(async move {
            match &allowed {
                None => self.send(self.map.iter().flex_ids(), sender).await,
                Some(allowed) => {
                    self.send(self.map.iter().time_interval(allowed), sender)
                        .await
                }
            }
        });
        HttpIter(Rc::new(RefCell::new(Some(receiver))))
    }

    fn fetch_count(self: Arc<Self>) -> LocalBoxFuture<'static, Result<usize, JsValue>> {
        async move { Ok(self.map.count().await.map_err(to_js_error)?) }.boxed_local()
    }

    fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    fn query_js(self: Arc<Self>, failure: &Failure) -> Inner<Value, ReadAsync> {
        SharedJs(self, failure.clone()).query()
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

    pub fn iter(&self) -> HttpIter {
        self.0.clone().iter(None)
    }

    #[wasm_bindgen(js_name = timeInterval)]
    pub fn time_interval(&self, allowed_intervals: Vec<f64>) -> Result<HttpIter, JsError> {
        let allowed = decode_intervals(allowed_intervals)?;
        Ok(self.0.clone().iter(Some(allowed)))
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

/// [`HttpSpatialIdMap`] の `iter` と `timeInterval` が返す、読めた分ずつ要素を返す列。
#[wasm_bindgen]
pub struct HttpIter(Rc<RefCell<Option<Receiver<Batch>>>>);

#[wasm_bindgen]
impl HttpIter {
    /// 次のまとまりを `[ID の数値列, 値の配列]` で返す。終わったら `undefined` を返す。
    #[wasm_bindgen(unchecked_return_type = "Promise<[Float64Array, unknown[]] | undefined>")]
    pub fn next(&self) -> Promise {
        let slot = self.0.clone();
        future_to_promise(async move {
            let mut receiver = slot.borrow_mut().take().ok_or_else(|| {
                JsError::new("next() was called before the previous call finished")
            })?;
            let batch = receiver.next().await;
            *slot.borrow_mut() = Some(receiver);
            batch.map_or(Ok(JsValue::UNDEFINED), |batch| batch.map(JsValue::from))
        })
    }
}
