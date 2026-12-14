mod compact;
mod edit;
mod impls;
mod iter;
mod overlay;
#[cfg(test)]
mod test;

use self::{edit::Op, overlay::Overlay};
use crate::collection::disk::{IoStats, io::PagedFile};
use crate::collection::format::{
    DiskValue, EncodedValue, Leaves, MetaPage, Node, NodePage, Page, PageId, ValueCodec, ValueType,
    VariantsPage,
};
use crate::collection::{
    SpatialIdIter, SpatialIdStream, mem, time_interval::Coalescer, time_reconstruct,
};
use crate::id::{dimension::Dimension, flex_id::ops::OverlapTargets};
use crate::{
    AllowedIntervals, Error, FlexId, IntoSpatialIds, RangeId, SingleId, StorageError, ZoomLevel,
};
use alloc::{boxed::Box, vec, vec::Vec};
use core::iter::FusedIterator;
use core::task::{Context, Poll, Waker};
use core::{future, marker::PhantomData, pin::pin};
use futures_util::{Stream, StreamExt, stream};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::{io, path::Path};

#[derive(Debug)]
pub struct SpatialIdMap<V> {
    file: PagedFile,
    /// 最後にコミットした世代。
    generation: u64,
    /// [`FlexId::ROOTS`] の各領域を受け持つルートのページ。値がなければ [`None`]。
    roots: [Option<PageId>; 2],
    /// 最後にコミットしたときの [`roots`](Self::roots)。[`abort`](Self::abort) で戻す先。
    committed_roots: [Option<PageId>; 2],
    /// 最後にコミットしたときの、割り当て済みのページ数。[`abort`](Self::abort) で戻す先。
    committed_len: u64,
    /// まだファイルの木に入れていない insert。読み出しはファイルの木にこれを重ねて辿る。
    buffer: mem::core::FlexTreeCore<EncodedValue>,
    /// 読み出しのために [`buffer`](Self::buffer) をファイルの木に重ねて預けたときのルート。
    /// 次に変更するときに [`roots`](Self::roots) にして、[`buffer`](Self::buffer) を空にする。
    // 読み出しは &self なので Mutex に入れる。中で待たないので、std の Mutex でよい
    applied: Mutex<Option<[Option<PageId>; 2]>>,
    /// 値とファイルに記録するバイト列との変換。
    codec: ValueCodec,
    value: PhantomData<fn() -> V>,
}

impl ValueType {
    /// disk 形式のファイルから、記録されている値の型だけを読む。
    ///
    /// ファイルが存在しなければ作らずに [`StorageError::Io`] を返す。
    pub async fn from_disk(path: impl AsRef<Path>) -> Result<Self, Error> {
        let path = path.as_ref();
        if !path.try_exists().map_err(StorageError::from)? {
            return Err(StorageError::from(io::Error::from(io::ErrorKind::NotFound)).into());
        }
        let file = PagedFile::open(path).await?;
        let header_len = PageId::FIRST_NODE.0;
        let header: Vec<_> = (0..file.len().min(header_len)).map(PageId).collect();
        let header = file.read_many(&header).await?;
        let value_type = MetaPage::read_header(&header)?
            .map(|(_, value_type)| value_type)
            .ok_or(StorageError::Corrupt);
        file.close().await?;
        Ok(value_type?)
    }
}

impl<V: DiskValue> SpatialIdMap<V> {
    /// [`DiskValue::encode`] が返せるバイト列の最大長。超える値を書き込むと [`StorageError::ValueTooLarge`](crate::StorageError::ValueTooLarge) になる。
    pub const MAX_VALUE_LEN: usize = EncodedValue::MAX_LEN;

    /// [`buffer`](Self::buffer) にためる、値を持つ [`FlexId`] の数の上限。
    const BUFFER_CAPACITY: usize = 1 << 16;

    /// ファイルを開く。存在しなければ空のファイルを作る。
    pub async fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        let value_type = V::value_type();
        let mut file = PagedFile::open(path).await?;
        let header_len = PageId::FIRST_NODE.0;
        let header: Vec<_> = (0..file.len().min(header_len)).map(PageId).collect();
        let header = file.read_many(&header).await?;

        let is_new_file = file.len() <= header_len && header.iter().all(|page| page.is_zeroed());

        file.reserve(header_len);

        let (generation, roots, codec) = match MetaPage::read_header(&header)? {
            Some((meta, found)) => (
                meta.generation(),
                meta.roots()?,
                ValueCodec::new(found, &value_type)?,
            ),
            None if is_new_file => {
                // メタページより先に永続化しておけば、作る途中で落ちても一覧のないメタページを読まない
                file.write(VariantsPage::PAGE_ID, VariantsPage::encode(&value_type)?)
                    .await?;
                file.sync().await?;
                let meta = MetaPage::new(0, [None, None], &value_type);
                Self::write_meta_page(&file, &meta).await?;
                (
                    0,
                    [None, None],
                    ValueCodec::new(value_type.clone(), &value_type)?,
                )
            }
            None => return Err(StorageError::Corrupt.into()),
        };

        Ok(SpatialIdMap {
            committed_len: file.len(),
            file,
            generation,
            roots,
            committed_roots: roots,
            codec,
            buffer: mem::core::FlexTreeCore::default(),
            applied: Mutex::default(),
            value: PhantomData,
        })
    }

    /// 空間に値を挿入する。既に値がある場所は上書きされる。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    pub async fn insert(&mut self, targets: impl IntoSpatialIds, value: V) -> Result<(), Error> {
        let value = self.codec.encode(&value)?;
        // 読み出しで重ねたルートがあれば、先にそれを使う。buffer を変えると、そのルートが中身と合わなくなる
        if self.applied_mut().is_some() {
            self.apply_buffer().await?;
        }
        // 1件ずつファイルの木を編集すると、通るページの復号と符号化を毎回やり直すので、メモリ上の木にためてまとめて入れる
        self.buffer.insert(targets.into_flex_ids(), value);
        if self.buffer.count() >= Self::BUFFER_CAPACITY {
            self.apply_buffer().await?;
        }
        Ok(())
    }

    /// まだ値のない場所にだけ挿入する（Upsert）。既に値がある場所はそのまま保つ。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    pub async fn upsert(&mut self, targets: impl IntoSpatialIds, value: V) -> Result<(), Error> {
        let value = self.codec.encode(&value)?;
        self.apply_buffer().await?;
        Ok(self
            .edit(targets.into_flex_ids(), Op::Upsert(value))
            .await?)
    }

    /// 指定した空間（`targets`）をツリーからくり抜き、削除された領域とその値を返す。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    /// 返す領域は [`get`](Self::get) と同じく `targets` を構成する [`FlexId`] ごとに切り取った断片で、
    /// 隣り合う同じ値の断片も結合しない。F が 0 以上の側、負の側の順に並び、それぞれの中は `targets` の順になる。
    pub async fn remove(
        &mut self,
        targets: impl IntoSpatialIds,
    ) -> Result<SpatialIdIter<vec::IntoIter<(FlexId, V)>>, Error> {
        let mut removed = Vec::new();
        self.apply_buffer().await?;
        self.edit(targets.into_flex_ids(), Op::Remove(&mut removed))
            .await?;
        Ok(SpatialIdIter::new(removed.into_iter()))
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
        let root_pages = self.read_roots().await?;
        let mut roots: [Option<Node>; 2] = [None, None];
        for target in targets.into_disjoint_flex_ids() {
            let i = target.root_index();
            let root = match &mut roots[i] {
                Some(root) => root,
                slot => {
                    let Some(page_id) = root_pages[i] else {
                        continue;
                    };
                    slot.insert(self.read_page(page_id).await?)
                }
            };
            self.collect(root, FlexId::ROOTS[i], &target, &mut found)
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

    /// マップに保持されているすべての空間と値のペアを、ページを読みながら返す。
    ///
    /// 返した列の `time_interval` で、時間方向に隣り合う同じ値を結合した列に切り替えられる。
    pub fn iter(&self) -> SpatialIdStream<impl Stream<Item = Result<(FlexId, V), Error>>, &Self> {
        SpatialIdStream::with_source(Box::pin(self.stream_leaves(&[RangeId::WHOLE])), self)
    }

    /// `targets` と重なる葉を、ページを非同期に読みながら返す。
    pub(super) fn stream_leaves<'a>(
        &'a self,
        targets: &'a [RangeId],
    ) -> impl Stream<Item = Result<(FlexId, V), Error>> + 'a {
        let (file, codec) = (&self.file, &self.codec);
        let read = move |ids: Vec<_>| async move { file.read_many(&ids).await };
        stream::once(self.read_roots()).flat_map(move |roots| match roots {
            Ok(roots) => Leaves::stream(roots, targets, codec, read).left_stream(),
            Err(err) => stream::once(async move { Err(err.into()) }).right_stream(),
        })
    }

    /// ここまでの変更をファイルに残す。
    ///
    /// 変更で預けたページのうち、今のルートから辿れるものだけをまとめて書く。
    pub async fn commit(&mut self) -> Result<(), Error> {
        self.apply_buffer().await?;
        self.file.flush(&self.staged_pages_in_use().await?).await?;
        self.file.sync().await?;
        Ok(self.write_meta(self.generation + 1).await?)
    }

    /// 最後のコミット以降の変更を捨て、直前のコミットの状態に戻す。
    pub fn abort(&mut self) {
        self.roots = self.committed_roots;
        self.buffer.clear();
        *self.applied_mut() = None;
        self.file.discard(self.committed_len);
    }

    /// ファイルを閉じる。コミットしていない変更は捨てる。
    pub async fn close(self) -> Result<(), Error> {
        Ok(self.file.close().await?)
    }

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

    /// [`reconstructed_time_ranges`](Self::reconstructed_time_ranges) を、マップ全体の最大ズームレベルに揃えた [`SingleId`] へ展開する。
    pub async fn flat_single_ids(
        &self,
        allowed_intervals: Option<&AllowedIntervals>,
    ) -> Result<impl Iterator<Item = (SingleId, V)> + use<V>, Error> {
        let ranges: Vec<_> = self
            .reconstructed_time_ranges(allowed_intervals)
            .await?
            .collect();
        let max_z = ranges.iter().map(|(range, _)| range.z()).max();
        Ok(ranges.into_iter().flat_map(move |(range, value)| {
            let max_z = max_z.expect("要素があれば最大ズームレベルがある");
            let range = if range.z() == max_z {
                range
            } else {
                range
                    .spatial_children_at_zoom(max_z)
                    .expect("全体の最大ズームレベルは各RangeIdのズーム以上")
            };
            range.single_ids().map(move |id| (id, value.clone()))
        }))
    }

    /// 領域 `this` の `node` のうち `target` と重なる領域と値を、`target` との共通部分に切り取って `found` に足す。
    async fn collect(
        &self,
        node: &Node,
        this: FlexId,
        target: &FlexId,
        found: &mut Vec<(FlexId, V)>,
    ) -> Result<(), StorageError> {
        let Some(overlap) = this.intersection(target) else {
            return Ok(());
        };
        match node {
            Node::Value(value) => found.push((overlap, self.codec.decode(value)?)),
            Node::RefPage { page_id, .. } => {
                let child = self.read_page(*page_id).await?;
                Box::pin(self.collect(&child, this, target, found)).await?;
            }
            Node::Branch { .. } | Node::Skip { .. } => {
                for (child, region) in node.children(&this)? {
                    Box::pin(self.collect(child, region, target, found)).await?;
                }
            }
        }
        Ok(())
    }

    /// マップが空かどうかを判定する。
    pub fn is_empty(&self) -> bool {
        self.roots == [None, None] && self.buffer.is_empty()
    }

    /// 開いてからの I/O の累計を返す。
    pub fn stats(&self) -> IoStats {
        self.file.stats()
    }

    /// ファイルの大きさ（バイト）を返す。どこからも参照されなくなったページも、[`compact`](Self::compact) するまでは含む。
    pub fn file_size(&self) -> u64 {
        self.file.len() * Page::SIZE as u64
    }

    /// マップのすべての値を削除する。永続化するには [`commit`](Self::commit) を呼ぶ。
    pub fn clear(&mut self) {
        self.roots = [None, None];
        self.buffer.clear();
        *self.applied_mut() = None;
    }

    /// 保持している [`FlexId`] の総数を返す。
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

    /// 保持しているすべての [`FlexId`] のうち、最大のズームレベル値を返す。空なら [`None`]。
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

    /// `allow` を満たす領域の葉を Z-order 昇順で辿る。
    async fn visit_leaves(
        &self,
        allow: impl Fn(&FlexId) -> bool,
        mut on_leaf: impl FnMut(FlexId, EncodedValue) -> Result<(), StorageError>,
    ) -> Result<(), StorageError> {
        let mut leaves = Leaves::new(self.read_roots().await?, &allow);
        let file = &self.file;
        while let Some(leaf) = leaves
            .next(&allow, |ids| async move { file.read_many(&ids).await })
            .await
        {
            let (id, value) = leaf?;
            on_leaf(id, value)?;
        }
        Ok(())
    }

    /// 世代 `generation` のメタページに今のルートを書き、永続化する。
    async fn write_meta(&mut self, generation: u64) -> Result<(), StorageError> {
        let meta = MetaPage::new(generation, self.roots, self.codec.file_type());
        Self::write_meta_page(&self.file, &meta).await?;
        self.generation = generation;
        self.committed_roots = self.roots;
        self.committed_len = self.file.len();
        Ok(())
    }

    /// 今のルートから辿れる、預けたままのページ。
    ///
    /// 預けたページが指すのは預けたページか書いたページで、書いたページは預けたページを指さないので、
    /// 預けたページの中だけを辿ればよい。
    async fn staged_pages_in_use(&self) -> Result<Vec<PageId>, StorageError> {
        let mut found = Vec::new();
        let mut seen = HashSet::new();
        let mut stack: Vec<PageId> = self.roots.iter().flatten().copied().collect();
        while let Some(page_id) = stack.pop() {
            if !self.file.is_staged(page_id) || !seen.insert(page_id) {
                continue;
            }
            found.push(page_id);
            self.read_page(page_id)
                .await?
                .for_each_ref_page(&mut |child| stack.push(*child));
        }
        Ok(found)
    }

    /// `meta` をメタページに書き、永続化する。
    async fn write_meta_page(file: &PagedFile, meta: &MetaPage) -> Result<(), StorageError> {
        let (page_id, page) = meta.encode();
        file.write(page_id, page).await?;
        file.sync().await
    }

    /// `target` の領域に `op` を施す。
    async fn edit(
        &mut self,
        target: impl IntoIterator<Item = FlexId>,
        mut op: Op<'_, V>,
    ) -> Result<(), StorageError> {
        let mut roots = self.roots;
        let mut pages = HashMap::new();
        for ((root, region), targets) in roots
            .iter_mut()
            .zip(&FlexId::ROOTS)
            .zip(FlexId::group_by_root(target))
        {
            if targets.is_empty() {
                continue;
            }
            let mut node = match *root {
                Some(page_id) => Some(self.read_page(page_id).await?),
                None => None,
            };
            let mut changed = false;
            for target in &targets {
                let (edited, did_change) = self
                    .edit_node(node, region, target, &mut op, &mut pages)
                    .await?;
                node = edited;
                changed |= did_change;
            }
            if changed {
                *root = node.map(|node| self.store(node));
            }
        }
        self.roots = roots;
        self.flush_if_full().await
    }

    /// [`buffer`](Self::buffer) をファイルの木に入れ、空にする。
    pub(super) async fn apply_buffer(&mut self) -> Result<(), StorageError> {
        if self.buffer.is_empty() {
            return Ok(());
        }
        self.roots = self.read_roots().await?;
        self.buffer.clear();
        *self.applied_mut() = None;
        self.flush_if_full().await
    }

    /// 読み出しで辿る木のルート（[`FlexId::ROOTS`] の順）。
    ///
    /// [`buffer`](Self::buffer) があれば、ファイルの木に重ねて預けたルートを返し、[`applied`](Self::applied) に覚えておく。
    async fn read_roots(&self) -> Result<[Option<PageId>; 2], StorageError> {
        if self.buffer.is_empty() {
            return Ok(self.roots);
        }
        if let Some(roots) = *self.applied() {
            return Ok(roots);
        }
        let overlaid = self.overlay_buffer().await?;
        Ok(self.stage_applied(overlaid))
    }

    /// [`read_roots`](Self::read_roots) と同じだが、ページを同期的に読む。
    fn read_roots_sync(&self) -> Result<[Option<PageId>; 2], StorageError> {
        if self.buffer.is_empty() {
            return Ok(self.roots);
        }
        if let Some(roots) = *self.applied() {
            return Ok(roots);
        }
        let overlaid = self.overlay_buffer_sync()?;
        Ok(self.stage_applied(overlaid))
    }

    /// [`buffer`](Self::buffer) を重ねたルート `overlaid` を預け、[`applied`](Self::applied) に覚えたルートを返す。
    fn stage_applied(&self, overlaid: [Option<Node>; 2]) -> [Option<PageId>; 2] {
        let roots = overlaid.map(|root| root.map(|node| self.store(node)));
        // 同時に読んだほかの呼び出しが先に覚えていても、どちらも同じ中身なので上書きしてよい
        *self.applied() = Some(roots);
        roots
    }

    fn applied(&self) -> MutexGuard<'_, Option<[Option<PageId>; 2]>> {
        // 覚えるのは書き終えたルートだけなので、ほかの呼び出しが panic しても中身は正しい
        self.applied.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn applied_mut(&mut self) -> &mut Option<[Option<PageId>; 2]> {
        self.applied
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// 預けたページが上限に達していれば、今のルートから辿れるものを書き出し、残りを捨てる。
    ///
    /// 新しいルートを [`roots`](Self::roots) に入れてから呼ぶ。入れる前に辿ると、編集中のページに辿り着けずに捨ててしまう。
    async fn flush_if_full(&self) -> Result<(), StorageError> {
        if self.file.is_staged_full() {
            self.file.flush(&self.staged_pages_in_use().await?).await?;
        }
        Ok(())
    }

    /// `node` をページに収まるよう分けて預け、ルートのページ番号を返す。ファイルには [`commit`](Self::commit) で書く。
    fn store(&self, node: Node) -> PageId {
        if let Node::RefPage { page_id, .. } = node {
            return page_id;
        }
        let (root_id, node_pages) = NodePage::split(node, || self.file.alloc());
        for (page_id, node_page) in node_pages {
            self.file.stage(page_id, Page::of(&*node_page));
        }
        root_id
    }

    /// ファイルの木に [`buffer`](Self::buffer) を重ねたルート（[`FlexId::ROOTS`] の順）。
    async fn overlay_buffer(&self) -> Result<[Option<Node>; 2], StorageError> {
        let top = self.buffer.to_disk_roots();
        Overlay::new(|page_id| self.read_page(page_id))
            .roots(self.roots, top)
            .await
    }

    /// [`overlay_buffer`](Self::overlay_buffer) と同じだが、ページを同期的に読む。
    fn overlay_buffer_sync(&self) -> Result<[Option<Node>; 2], StorageError> {
        let top = self.buffer.to_disk_roots();
        let load = |page_id| {
            let page = self.file.read_many_sync(&[page_id]);
            future::ready(page.and_then(|pages| NodePage::read(&pages[0])))
        };
        let mut overlay = Overlay::new(load);
        let overlaid = pin!(overlay.roots(self.roots, top));
        // ページを読む Future はすぐに終わるので、一度 poll すれば重ね終わる
        match overlaid.poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(overlaid) => overlaid,
            Poll::Pending => unreachable!("待つ Future を渡していない"),
        }
    }

    /// ページ `page_id` の Node を読み出す。
    async fn read_page(&self, page_id: PageId) -> Result<Node, StorageError> {
        NodePage::read(&*self.file.read(page_id).await?)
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
