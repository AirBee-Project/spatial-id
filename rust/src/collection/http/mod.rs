//! disk 形式のファイルを HTTP の Range リクエストで読む、読み取り専用のコレクション。
//!
//! 空間IDの集合は、値を持たない [`SpatialIdMap<()>`] として扱う。

use crate::collection::format::{
    DiskValue, EncodedValue, Leaves, MetaPage, Page, PageCache, PageId, ValueCodec, ValueType,
};
use crate::collection::time_interval::Coalescer;
use crate::collection::{SpatialIdIter, SpatialIdStream, time_reconstruct};
use crate::id::{dimension::Dimension, flex_id::ops::OverlapTargets};
use crate::query::{QueryStream, ReadAsync, SafeValue, Source};
use crate::{
    AllowedIntervals, Error, FlexId, IntoSpatialIds, RangeId, SingleId, StorageError, ZoomLevel,
};
use alloc::{boxed::Box, string::String, vec, vec::Vec};
use core::iter::{self, FusedIterator};
use core::{fmt, marker::PhantomData, ops::Range};
use futures_util::Stream;
use futures_util::future::try_join_all;
use reqwest::header::{ETAG, HeaderValue, IF_MATCH, RANGE};
use reqwest::{Client, IntoUrl, StatusCode, Url};
use std::{collections::HashMap, sync::Mutex, sync::OnceLock, sync::PoisonError};

/// HTTP で読む、disk 形式の空間IDごとに値を持つマップ。
pub struct SpatialIdMap<V> {
    client: Client,
    url: Url,
    /// 開いたときのファイルの `ETag`。読むたびに `If-Match` で送り、置き換えに気づけるようにする。
    etag: Option<HeaderValue>,
    roots: [Option<PageId>; 2],
    /// 読んだページ。中身は [`etag`](Self::etag) の版に固定されるので、無効化せずに使い回す。
    cache: Mutex<PageCache>,
    /// 値とファイルに記録するバイト列との変換。
    codec: ValueCodec,
    value: PhantomData<fn() -> V>,
}

impl ValueType {
    /// HTTP 上の disk 形式のファイルから、記録されている値の型だけを読む。
    pub async fn from_http(url: impl IntoUrl) -> Result<Self, Error> {
        Self::from_http_with_client(SpatialIdMap::<()>::shared_client()?, url).await
    }

    /// [`from_http`](Self::from_http) と同じだが、`client` で読む。
    pub async fn from_http_with_client(client: Client, url: impl IntoUrl) -> Result<Self, Error> {
        let (_, _, header) = SpatialIdMap::<()>::fetch_header(&client, url).await?;
        let (_, value_type) = MetaPage::read_header(&header)?.ok_or(StorageError::Corrupt)?;
        Ok(value_type)
    }
}

impl SpatialIdMap<u8> {
    /// Wasm ブリッジ用。指定したバリアント名一覧で列挙型ファイルを開き、`variants` のインデックスで値を読む。
    #[doc(hidden)]
    pub async fn __open_enum(url: impl IntoUrl, variants: Vec<String>) -> Result<Self, Error> {
        Self::open_raw(Self::shared_client()?, url, ValueType::Enum(variants)).await
    }
}

impl<V: DiskValue> SpatialIdMap<V> {
    /// 1 つの Range にまとめて読む、ページの間の隙間の上限。
    /// 往復が 1 回増える待ち時間は、数ページを余分に受け取る時間より長くなりやすい。
    const MAX_GAP_PAGES: u64 = 4;

    /// [`open`](Self::open) が使う [`Client`]。接続を使い回せるよう、全体で 1 つにする。
    fn shared_client() -> Result<Client, StorageError> {
        static CLIENT: OnceLock<Result<Client, StorageError>> = OnceLock::new();
        CLIENT
            .get_or_init(|| Client::builder().build().map_err(StorageError::from))
            .clone()
    }

    /// `url` のファイルを開く。最初のコミットより前のファイルは開けない。
    ///
    /// 読んだページは、最近使ったものから 16 MiB まで持ち、読み直さない。
    ///
    /// 開いたファイルどうしで接続を使い回す、既定の [`Client`] で読む。
    /// タイムアウトやヘッダーを変えるときは [`open_with_client`](Self::open_with_client) を使う。
    pub async fn open(url: impl IntoUrl) -> Result<Self, Error> {
        Self::open_with_client(Self::shared_client()?, url).await
    }

    /// [`open`](Self::open) と同じだが、`client` で読む。
    pub async fn open_with_client(client: Client, url: impl IntoUrl) -> Result<Self, Error> {
        Self::open_raw(client, url, V::value_type()).await
    }

    async fn fetch_header(
        client: &Client,
        url: impl IntoUrl,
    ) -> Result<(Url, Option<HeaderValue>, Vec<Box<Page>>), StorageError> {
        let url = url.into_url()?;
        let response = client
            .get(url.clone())
            .header(RANGE, Self::range_header(0..PageId::FIRST_NODE.0))
            .send()
            .await?;
        Self::check_status(response.status())?;
        // `W/` 付きの ETag は If-Match の比較で一致しないので、送ると常に 412 になる
        let etag = response
            .headers()
            .get(ETAG)
            .filter(|etag| !etag.as_bytes().starts_with(b"W/"))
            .cloned();
        let body = response.bytes().await?;
        let header: Vec<_> = body
            .chunks(Page::SIZE)
            .take(PageId::FIRST_NODE.0 as usize)
            .map(Page::from_bytes)
            .collect();
        Ok((url, etag, header))
    }

    async fn open_raw(
        client: Client,
        url: impl IntoUrl,
        value_type: ValueType,
    ) -> Result<Self, Error> {
        let (url, etag, header) = Self::fetch_header(&client, url).await?;
        let (meta, found) = MetaPage::read_header(&header)?.ok_or(StorageError::Corrupt)?;
        let roots = meta.roots()?;
        let codec = ValueCodec::new(found, &value_type)?;
        Ok(SpatialIdMap {
            client,
            url,
            etag,
            roots,
            cache: Mutex::default(),
            codec,
            value: PhantomData,
        })
    }

    /// 指定した空間と重なる領域を、指定した空間との共通部分に切り取って値とともに返す。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    /// `targets` 同士が重なっていても、同じ領域を重複して返すことはない。
    pub async fn get(
        &self,
        targets: impl IntoSpatialIds,
    ) -> Result<SpatialIdIter<vec::IntoIter<(FlexId, V)>>, Error> {
        let mut found = Vec::new();
        for target in targets.into_disjoint_flex_ids() {
            self.visit_leaves(
                |region| region.intersection(&target).is_some(),
                |id, value| {
                    let overlap = id
                        .intersection(&target)
                        .expect("辿った葉は target と重なる");
                    found.push((overlap, self.codec.decode(&value)?));
                    Ok(())
                },
            )
            .await?;
        }
        Ok(SpatialIdIter::new(found.into_iter()))
    }

    /// [`get`](Self::get) と異なり切り取りを行わず、`targets` と重なった空間IDと値をそのまま返す。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    pub async fn get_overlapping(
        &self,
        targets: impl IntoSpatialIds,
    ) -> Result<SpatialIdIter<vec::IntoIter<(FlexId, V)>>, Error> {
        let targets = OverlapTargets::new(targets.into_range_ids());
        let mut found = Vec::new();
        self.visit_leaves(
            |region| targets.matches(region),
            |id, value| {
                found.push((id, self.codec.decode(&value)?));
                Ok(())
            },
        )
        .await?;
        Ok(SpatialIdIter::new(found.into_iter()))
    }

    /// マップ内のエントリを時間方向に再結合し、値ごとに `(RangeId, V)` を返す。
    ///
    /// `allowed_intervals` の扱いは [`mem::SpatialIdMap::reconstructed_time_ranges`](crate::collection::mem::SpatialIdMap::reconstructed_time_ranges) と同じ。
    pub async fn reconstructed_time_ranges(
        &self,
        allowed_intervals: Option<&AllowedIntervals>,
    ) -> Result<impl ExactSizeIterator<Item = (RangeId, V)> + FusedIterator + use<V>, Error> {
        let mut rows = Vec::new();
        self.visit_leaves(
            |_| true,
            |id, value| {
                rows.push((id, value));
                Ok(())
            },
        )
        .await?;
        let has_temporal_split = rows.iter().any(|(id, _)| {
            id.finer_dimensions_than(&FlexId::ROOTS[id.root_index()])
                .contains(Dimension::T)
        });
        let ranges: Vec<_> =
            time_reconstruct::reconstruct(rows.into_iter(), has_temporal_split, allowed_intervals)
                .map(|(range, value)| Ok((range, self.codec.decode(&value)?)))
                .collect::<Result<_, StorageError>>()?;
        Ok(ranges.into_iter())
    }

    /// [`reconstructed_time_ranges`](Self::reconstructed_time_ranges) の結果を、マップ全体の最大ズームレベルに揃えた `(SingleId, V)` に展開して返す。
    pub async fn flat_single_ids(
        &self,
        allowed_intervals: Option<&AllowedIntervals>,
    ) -> Result<impl FusedIterator<Item = (SingleId, V)> + use<V>, Error> {
        let ranges: Vec<_> = self
            .reconstructed_time_ranges(allowed_intervals)
            .await?
            .collect();
        let max_z = ranges.iter().map(|(range, _)| range.z()).max();
        Ok(ranges
            .into_iter()
            .flat_map(move |(range, value)| {
                let max_z = max_z.expect("要素があれば最大ズームレベルがある");
                let range = if range.z() == max_z {
                    range
                } else {
                    range
                        .spatial_children_at_zoom(max_z)
                        .expect("全体の最大ズームレベルは各RangeIdのズーム以上")
                };
                range.single_ids().map(move |id| (id, value.clone()))
            })
            .fuse())
    }

    /// マップが保持している空間IDのうち、最大の空間ズームレベルを返す。空なら [`None`]。
    pub async fn max_zoomlevel(&self) -> Result<Option<ZoomLevel>, Error> {
        let mut max_z: Option<ZoomLevel> = None;
        self.visit_leaves(
            |_| true,
            |id, _| {
                let z = id.spatial_max_zoomlevel();
                max_z = Some(max_z.map_or(z, |cur| cur.max(z)));
                Ok(())
            },
        )
        .await?;
        Ok(max_z)
    }

    /// マップに保持されているすべての空間と値のペアを、ページを読みながら返す。
    ///
    /// 返した列の `time_interval` で、時間方向に隣り合う同じ値を結合した列に切り替えられる。
    pub fn iter(&self) -> SpatialIdStream<impl Stream<Item = Result<(FlexId, V), Error>>, &Self> {
        let leaves = Leaves::stream(self.roots, &[RangeId::WHOLE], &self.codec, move |ids| {
            self.read_pages(ids)
        });
        SpatialIdStream::with_source(Box::pin(leaves), self)
    }

    /// 値を持つ [`FlexId`] の数を返す。
    pub async fn count(&self) -> Result<usize, Error> {
        let mut count = 0usize;
        self.visit_leaves(
            |_| true,
            |_, _| {
                count += 1;
                Ok(())
            },
        )
        .await?;
        Ok(count)
    }

    /// マップが空かどうかを判定する。
    pub fn is_empty(&self) -> bool {
        self.roots == [None, None]
    }

    /// `allow` を満たす領域の葉を Z-order 昇順で辿る。
    async fn visit_leaves(
        &self,
        allow: impl Fn(&FlexId) -> bool,
        mut on_leaf: impl FnMut(FlexId, EncodedValue) -> Result<(), StorageError>,
    ) -> Result<(), StorageError> {
        let mut leaves = Leaves::new(self.roots, &allow);
        while let Some(leaf) = leaves.next(&allow, |ids| self.read_pages(ids)).await {
            let (id, value) = leaf?;
            on_leaf(id, value)?;
        }
        Ok(())
    }

    /// `ids` が示すページを、`ids` の順に読み出す。
    ///
    /// 近いページを 1 つの Range にまとめ、離れた Range は並行に読む。
    async fn read_pages(&self, ids: Vec<PageId>) -> Result<Vec<Box<Page>>, StorageError> {
        let mut pages: HashMap<_, _> = {
            let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
            ids.iter()
                .filter_map(|id| Some((*id, cache.get(*id)?)))
                .collect()
        };
        let mut missing: Vec<u64> = ids
            .iter()
            .filter(|id| !pages.contains_key(*id))
            .map(|id| id.0)
            .collect();
        missing.sort_unstable();
        missing.dedup();
        let fetched = try_join_all(
            Self::coalesce(&missing)
                .into_iter()
                .map(|range| self.fetch(range)),
        )
        .await?;
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        for (id, page) in fetched.into_iter().flatten() {
            cache.insert(id, page.clone());
            pages.insert(id, page);
        }
        ids.iter()
            .map(|id| pages.get(id).cloned().ok_or(StorageError::Corrupt))
            .collect()
    }

    /// 昇順の `ids` を、隙間が [`MAX_GAP_PAGES`](Self::MAX_GAP_PAGES) 以下のものどうしでまとめた範囲。
    fn coalesce(ids: &[u64]) -> Vec<Range<u64>> {
        let mut ranges: Vec<Range<u64>> = Vec::new();
        for &id in ids {
            match ranges.last_mut() {
                Some(range) if id - range.end <= Self::MAX_GAP_PAGES => range.end = id + 1,
                _ => ranges.push(id..id + 1),
            }
        }
        ranges
    }

    /// `pages` の範囲のページを 1 回のリクエストで読む。ファイルの末尾で途切れた分はゼロのページになり、
    /// 辿るとチェックサムが合わずに [`StorageError::Corrupt`] になる。
    async fn fetch(&self, pages: Range<u64>) -> Result<Vec<(PageId, Box<Page>)>, StorageError> {
        let mut request = self
            .client
            .get(self.url.clone())
            .header(RANGE, Self::range_header(pages.clone()));
        if let Some(etag) = &self.etag {
            request = request.header(IF_MATCH, etag);
        }
        let response = request.send().await?;
        Self::check_status(response.status())?;
        // If-Match に従わないサーバーでも、返した ETag が変わっていれば置き換えに気づける
        if let Some(etag) = &self.etag
            && response.headers().get(ETAG).is_some_and(|got| got != etag)
        {
            return Err(StorageError::Modified);
        }
        let skip = match response.status() {
            // Range に対応しないサーバーはファイル全体を返す
            StatusCode::OK => usize::try_from(Page::offset(PageId(pages.start)))
                .map_err(|_| StorageError::Corrupt)?,
            _ => 0,
        };
        let body = response.bytes().await?;
        let read = body
            .get(skip..)
            .unwrap_or_default()
            .chunks(Page::SIZE)
            .map(Page::from_bytes)
            .chain(iter::repeat_with(Page::new));
        Ok(pages.map(PageId).zip(read).collect())
    }

    /// `pages` の範囲のページを求める `Range` ヘッダーの値。
    fn range_header(pages: Range<u64>) -> String {
        let start = Page::offset(PageId(pages.start));
        let end = Page::offset(PageId(pages.end)) - 1;
        format!("bytes={start}-{end}")
    }

    /// 本文を読める応答か確かめる。
    fn check_status(status: StatusCode) -> Result<(), StorageError> {
        match status {
            StatusCode::OK | StatusCode::PARTIAL_CONTENT => Ok(()),
            StatusCode::PRECONDITION_FAILED => Err(StorageError::Modified),
            // 求めたページがすべてファイルの末尾より先にある
            StatusCode::RANGE_NOT_SATISFIABLE => Err(StorageError::Corrupt),
            status => Err(StorageError::Http {
                status: Some(status.as_u16()),
                message: status.to_string(),
            }),
        }
    }
}

impl<V: DiskValue + Ord> SpatialIdMap<V> {
    /// マップ全体に存在する値の範囲 `(最小, 最大)`。空なら [`None`]。
    pub async fn value_range(&self) -> Result<Option<(V, V)>, Error> {
        let mut range: Option<(V, V)> = None;
        self.visit_leaves(
            |_| true,
            |_, encoded| {
                let value: V = self.codec.decode(&encoded)?;
                range = Some(match range.take() {
                    None => (value.clone(), value),
                    Some((min, max)) => (min.min(value.clone()), max.max(value)),
                });
                Ok(())
            },
        )
        .await?;
        Ok(range)
    }
}

impl<St, V> SpatialIdStream<St, &SpatialIdMap<V>>
where
    St: Stream<Item = Result<(FlexId, V), Error>> + Unpin,
    V: DiskValue + PartialEq,
{
    /// 空間の形と値が同じで時間方向に隣り合う要素を最長まで結合し、`allowed` のうち区間を割り切る最も粗い単位で表した
    /// [`RangeId`] と値を返す。**ズームレベルは変えない**。
    ///
    /// 全件を集めずに、ページを読みながら結合を進める。読み出しに失敗すると、その位置で [`Err`] を返して終わる。
    pub fn time_interval(
        self,
        allowed: &AllowedIntervals,
    ) -> SpatialIdStream<impl Stream<Item = Result<(RangeId, V), Error>>> {
        let (input, map) = self.into_parts();
        let merged = Coalescer::coalesce_stream(
            input,
            move |probe| async move {
                map.get_overlapping(RangeId::from(probe))
                    .await
                    .map(SpatialIdIter::flex_ids)
            },
            allowed,
        );
        SpatialIdStream::new(Box::pin(merged))
    }
}

impl<V> fmt::Debug for SpatialIdMap<V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SpatialIdMap")
            .field("url", &self.url)
            .field("etag", &self.etag)
            .field("roots", &self.roots)
            .finish_non_exhaustive()
    }
}

impl<V: DiskValue + SafeValue + 'static> Source for SpatialIdMap<V> {
    type Value = V;
    type Mode = ReadAsync;

    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, V> {
        Box::pin(Leaves::stream(
            self.roots,
            targets,
            &self.codec,
            move |ids| self.read_pages(ids),
        ))
    }
}
