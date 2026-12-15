//! 使われていないページを詰め、生きているページを木の行きがけ順に並べ直す。
//!
//! 生きているページの中身はメモリに溜めず、ページ同士の参照だけを持って並べる順を決め、
//! 書き出すときに少しずつ読み直す。使うメモリは、ファイルの大きさではなくページの数に比例する小さな量で済む。

use super::SpatialIdMap;
use crate::collection::format::{DiskValue, MetaPage, Node, NodePage, Page, PageId};
use crate::{Error, StorageError};
use alloc::{boxed::Box, vec::Vec};
use std::collections::{HashMap, HashSet};

/// 一度に読み書きするページ数。多いほど I/O が並行に進むが、その分のページと Node を一度にメモリに持つ。
const BATCH_LEN: usize = 1024;

impl<V: DiskValue> SpatialIdMap<V> {
    /// ここまでの変更をコミットし、ファイルを生きているページだけに詰め直す。
    pub async fn compact(&mut self) -> Result<(), Error> {
        self.apply_buffer().await?;
        let roots = self.roots;
        let order = self.live_pages_in_preorder().await?;
        let len = order.len() as u64;

        // 落ちても今のルートから辿れるページを壊さないよう、いったん末尾へ写してコミットし、そこから先頭へ写す
        let tail = self.file.len();
        let to_tail: HashMap<PageId, PageId> = order
            .iter()
            .zip(tail..)
            .map(|(old, new)| (*old, PageId(new)))
            .collect();
        self.relocate(&order, tail, |page_id| to_tail[&page_id])
            .await?;
        self.roots = roots.map(|root| root.map(|root| to_tail[&root]));
        drop(to_tail);
        self.persist_both_meta_pages().await?;

        let header_len = PageId::FIRST_NODE.0;
        // 末尾へ写したページは並べ直した順に並んでいるので、位置をずらすだけで先頭での番号になる
        let to_head = |page_id: PageId| PageId(page_id.0 - tail + header_len);
        let copied: Vec<PageId> = (tail..tail + len).map(PageId).collect();
        self.relocate(&copied, header_len, to_head).await?;
        self.roots = self.roots.map(|root| root.map(to_head));
        self.persist_both_meta_pages().await?;
        self.file.truncate(header_len + len).await?;
        self.committed_len = self.file.len();
        Ok(())
    }

    /// ルートから辿れるページの番号を、木の行きがけ順に並べる。
    ///
    /// ページの中身は持たず、各ページが指す子のページ番号だけを覚える。
    async fn live_pages_in_preorder(&self) -> Result<Vec<PageId>, StorageError> {
        let mut children_of: HashMap<PageId, Box<[PageId]>> = HashMap::new();
        let mut queued = HashSet::new();
        let mut frontier: Vec<PageId> = Vec::new();
        for page_id in self.roots.iter().flatten().copied() {
            if queued.insert(page_id) {
                frontier.push(page_id);
            }
        }
        while !frontier.is_empty() {
            let mut next = Vec::new();
            for batch in frontier.chunks(BATCH_LEN) {
                for (page_id, page) in batch.iter().zip(self.file.read_many(batch).await?) {
                    let mut node = NodePage::read(&page)?;
                    let mut children = Vec::new();
                    node.for_each_ref_page(&mut |child| {
                        children.push(*child);
                        if queued.insert(*child) {
                            next.push(*child);
                        }
                    });
                    children_of.insert(*page_id, children.into_boxed_slice());
                }
            }
            frontier = next;
        }
        drop(queued);

        enum Visit {
            Active,
            Done,
        }
        enum Frame {
            Enter(PageId),
            Exit(PageId),
        }

        let mut pages = Vec::with_capacity(children_of.len());
        let mut state: HashMap<PageId, Visit> = HashMap::with_capacity(children_of.len());
        let mut stack: Vec<Frame> = self
            .roots
            .iter()
            .rev()
            .flatten()
            .copied()
            .map(Frame::Enter)
            .collect();
        while let Some(frame) = stack.pop() {
            match frame {
                Frame::Exit(page_id) => {
                    state.insert(page_id, Visit::Done);
                }
                Frame::Enter(page_id) => match state.get(&page_id) {
                    Some(Visit::Active) => return Err(StorageError::Corrupt),
                    Some(Visit::Done) => {}
                    None => {
                        state.insert(page_id, Visit::Active);
                        stack.push(Frame::Exit(page_id));
                        let children = children_of
                            .remove(&page_id)
                            .expect("ルートから辿れるページはすべて読んである");
                        stack.extend(children.iter().rev().copied().map(Frame::Enter));
                        pages.push(page_id);
                    }
                },
            }
        }
        Ok(pages)
    }

    /// `sources` のページを読み、指す子のページ番号を `relocated` で付け替えて、`base` から順に書く。
    async fn relocate(
        &mut self,
        sources: &[PageId],
        base: u64,
        relocated: impl Fn(PageId) -> PageId,
    ) -> Result<(), StorageError> {
        self.file.reserve(base + sources.len() as u64);
        for (batch, start) in sources.chunks(BATCH_LEN).zip((base..).step_by(BATCH_LEN)) {
            let mut written = Vec::with_capacity(batch.len());
            for (page, new_id) in self.file.read_many(batch).await?.iter().zip(start..) {
                let mut node = NodePage::read(page)?;
                node.for_each_ref_page(&mut |child| *child = relocated(*child));
                let node_page = NodePage::encode(&node);
                written.push((PageId(new_id), Page::of(&*node_page)));
            }
            self.file.write_many(written).await?;
        }
        Ok(())
    }

    /// 書いたページを永続化し、今のルートを両方のメタページに書く。
    async fn persist_both_meta_pages(&mut self) -> Result<(), StorageError> {
        self.file.sync().await?;
        for _ in MetaPage::PAGE_IDS {
            self.write_meta(self.generation + 1).await?;
        }
        Ok(())
    }
}

impl Node {
    pub(super) fn for_each_ref_page(&mut self, f: &mut impl FnMut(&mut PageId)) {
        match self {
            Node::RefPage { page_id, .. } => f(page_id),
            Node::Branch { lower, upper, .. } => {
                lower.for_each_ref_page(f);
                upper.for_each_ref_page(f);
            }
            Node::Skip { child, .. } => child.for_each_ref_page(f),
            Node::Value(_) => {}
        }
    }
}
