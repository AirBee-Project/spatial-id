//! HTTP で読んだページの持ち方。読んだページを残し、読んでいる途中のページを同時に求めた読み出しどうしで共有する。

use crate::StorageError;
use crate::collection::format::{Page, PageCache, PageId};
use alloc::{boxed::Box, sync::Arc, vec::Vec};
use core::ops::Range;
use core::task::{Poll, Waker};
use futures_util::future::{join, join_all, poll_fn};
use std::{collections::HashMap, sync::Mutex, sync::PoisonError};

/// 1 つの Range を読んだページ。読み出しどうしで共有する。
type Fetched = Arc<[(PageId, Box<Page>)]>;

/// 読んだページと、読んでいる途中のページ。
#[derive(Default)]
pub(super) struct Pages {
    /// 読んだページ。中身は開いたときの版に固定されるので、無効化せずに使い回す。
    cache: Mutex<PageCache>,
    /// 読んでいる途中のページと、そのページを含む Range の読み込み。
    inflight: Mutex<HashMap<PageId, Arc<Fetching>>>,
}

/// 1 つの Range の読み込み。読み始めた読み出しが読み、同じページを求めたほかの読み出しはその結果を待つ。
///
/// Future そのものを共有すると、wasm32 で [`Send`] にならない fetch の Future をマップに持つことになるため、結果だけを共有する。
struct Fetching {
    range: Range<u64>,
    state: Mutex<State>,
}

enum State {
    /// 読んでいる途中。結果を待つ読み出しの [`Waker`] を持つ。
    Reading(Vec<Waker>),
    /// 読み終えた。
    Done(Result<Fetched, StorageError>),
    /// 読み始めた読み出しが、読み終える前にやめた。待っていた読み出しは自分で読み直す。
    Abandoned,
}

impl Fetching {
    /// 状態を `state` にし、待っている読み出しを起こす。
    fn finish(&self, state: State) {
        let previous = core::mem::replace(
            &mut *self.state.lock().unwrap_or_else(PoisonError::into_inner),
            state,
        );
        if let State::Reading(wakers) = previous {
            wakers.into_iter().for_each(Waker::wake);
        }
    }

    /// 読み終えるかやめられるまで待ち、読めたページを返す。やめられたら [`None`]。
    async fn wait(&self) -> Option<Result<Fetched, StorageError>> {
        poll_fn(|cx| {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            match &mut *state {
                State::Reading(wakers) => {
                    wakers.push(cx.waker().clone());
                    Poll::Pending
                }
                State::Done(read) => Poll::Ready(Some(read.clone())),
                State::Abandoned => Poll::Ready(None),
            }
        })
        .await
    }
}

/// 読み始めた読み込みを、読み終える前に drop されたらやめたことにする。待っている読み出しが読み直せるようにするため。
struct Reading<'a> {
    inflight: &'a Mutex<HashMap<PageId, Arc<Fetching>>>,
    fetching: Vec<Arc<Fetching>>,
}

impl Reading<'_> {
    /// 読み込み `fetching` を `state` で終え、読んでいる途中のページから外す。
    fn finish(&self, fetching: &Arc<Fetching>, state: State) {
        let mut inflight = self.inflight.lock().unwrap_or_else(PoisonError::into_inner);
        for page in fetching.range.clone() {
            if inflight
                .get(&PageId(page))
                .is_some_and(|found| Arc::ptr_eq(found, fetching))
            {
                inflight.remove(&PageId(page));
            }
        }
        drop(inflight);
        fetching.finish(state);
    }
}

impl Drop for Reading<'_> {
    fn drop(&mut self) {
        for fetching in &self.fetching {
            let reading = matches!(
                *fetching
                    .state
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner),
                State::Reading(_)
            );
            if reading {
                self.finish(fetching, State::Abandoned);
            }
        }
    }
}

impl Pages {
    /// `ids` が示すページを、`ids` の順に返す。
    ///
    /// 読んだことのあるページは読み直さず、ほかの読み出しが読んでいる途中のページはその結果を待つ。
    /// 残りは隙間が `max_gap` ページ以下のものどうしを 1 つの Range にまとめ、`fetch` で並行に読む。
    pub(super) async fn read<Fut>(
        &self,
        ids: &[PageId],
        max_gap: u64,
        fetch: impl Fn(Range<u64>) -> Fut,
    ) -> Result<Vec<Box<Page>>, StorageError>
    where
        Fut: Future<Output = Result<Vec<(PageId, Box<Page>)>, StorageError>>,
    {
        let mut pages: HashMap<PageId, Box<Page>> = HashMap::new();
        loop {
            let (reading, waiting) = self.plan(ids, &mut pages, max_gap);
            if reading.fetching.is_empty() && waiting.is_empty() {
                break;
            }
            let fetches = reading.fetching.iter().map(|fetching| {
                let read = fetch(fetching.range.clone());
                async move { (fetching, read.await.map(Arc::from)) }
            });
            let (fetched, waited) = join(
                join_all(fetches),
                join_all(waiting.iter().map(|fetching| fetching.wait())),
            )
            .await;
            let mut failure = None;
            for (fetching, read) in fetched {
                if let Ok(read) = &read {
                    self.keep(read, &mut pages);
                }
                failure = failure.or(read.as_ref().err().cloned());
                reading.finish(fetching, State::Done(read));
            }
            if let Some(failure) = failure {
                return Err(failure);
            }
            // やめられた読み込みのページは、次の周回で自分で読む
            for read in waited.into_iter().flatten() {
                self.keep(&read?, &mut pages);
            }
        }
        ids.iter()
            .map(|id| pages.get(id).cloned().ok_or(StorageError::Corrupt))
            .collect()
    }

    /// `ids` のうち `pages` にないページを、キャッシュから `pages` に移し、残りを読み始めるものと待つものに分ける。
    fn plan<'a>(
        &'a self,
        ids: &[PageId],
        pages: &mut HashMap<PageId, Box<Page>>,
        max_gap: u64,
    ) -> (Reading<'a>, Vec<Arc<Fetching>>) {
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        let mut inflight = self.inflight.lock().unwrap_or_else(PoisonError::into_inner);
        let mut waiting: Vec<Arc<Fetching>> = Vec::new();
        let mut missing = Vec::new();
        for id in ids {
            if pages.contains_key(id) {
                continue;
            }
            if let Some(page) = cache.get(*id) {
                pages.insert(*id, page);
            } else if let Some(fetching) = inflight.get(id) {
                if !waiting.iter().any(|w| Arc::ptr_eq(w, fetching)) {
                    waiting.push(fetching.clone());
                }
            } else {
                missing.push(id.0);
            }
        }
        missing.sort_unstable();
        missing.dedup();
        let fetching: Vec<_> = coalesce(&missing, max_gap)
            .into_iter()
            .map(|range| {
                let fetching = Arc::new(Fetching {
                    range: range.clone(),
                    state: Mutex::new(State::Reading(Vec::new())),
                });
                for page in range {
                    inflight.insert(PageId(page), fetching.clone());
                }
                fetching
            })
            .collect();
        let reading = Reading {
            inflight: &self.inflight,
            fetching,
        };
        (reading, waiting)
    }

    /// 読めたページ `read` をキャッシュと `pages` に入れる。
    fn keep(&self, read: &[(PageId, Box<Page>)], pages: &mut HashMap<PageId, Box<Page>>) {
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        for (id, page) in read {
            cache.insert(*id, page.clone());
            pages.insert(*id, page.clone());
        }
    }
}

/// 昇順の `ids` を、隙間が `max_gap` 以下のものどうしでまとめた範囲。
fn coalesce(ids: &[u64], max_gap: u64) -> Vec<Range<u64>> {
    let mut ranges: Vec<Range<u64>> = Vec::new();
    for &id in ids {
        match ranges.last_mut() {
            Some(range) if id - range.end <= max_gap => range.end = id + 1,
            _ => ranges.push(id..id + 1),
        }
    }
    ranges
}

#[cfg(test)]
mod test;
