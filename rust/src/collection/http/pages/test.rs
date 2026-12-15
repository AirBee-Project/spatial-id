use super::*;
use core::pin::Pin;
use core::task::{Context, Poll};
use futures_util::future::{BoxFuture, FutureExt, join};
use std::sync::atomic::{AtomicBool, Ordering};

/// 読み込みが呼ばれた Range の `(先頭, 末尾)`。
type Log = Arc<Mutex<Vec<(u64, u64)>>>;

/// テスト用の読み込み。
type Fetch = BoxFuture<'static, Result<Vec<(PageId, Box<Page>)>, StorageError>>;

/// 1 回だけ待ってから終わる Future。読み込みの途中にほかの読み出しを割り込ませる。
struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// `range` のページを、1 回待ってから返す読み込み。呼ばれた Range を `log` に残す。
fn fetch(log: &Log, fail: bool) -> impl Fn(Range<u64>) -> Fetch {
    gated(log, fail, None)
}

/// [`fetch`] と同じだが、`gate` を渡すと、1 回ではなく `gate` が立つまで待つ。
fn gated(log: &Log, fail: bool, gate: Option<Arc<AtomicBool>>) -> impl Fn(Range<u64>) -> Fetch {
    let log = log.clone();
    move |range| {
        log.lock().unwrap().push((range.start, range.end));
        let gate = gate.clone();
        async move {
            match gate {
                Some(gate) => {
                    futures_util::future::poll_fn(|cx| {
                        if gate.load(Ordering::Relaxed) {
                            Poll::Ready(())
                        } else {
                            cx.waker().wake_by_ref();
                            Poll::Pending
                        }
                    })
                    .await
                }
                None => YieldOnce(false).await,
            }
            if fail {
                return Err(StorageError::Corrupt);
            }
            Ok(range.map(|id| (PageId(id), Page::new())).collect())
        }
        .boxed()
    }
}

fn ids(ids: &[u64]) -> Vec<PageId> {
    ids.iter().copied().map(PageId).collect()
}

#[compio::test]
async fn 同時に求めた同じページは一度だけ読む() {
    let pages = Pages::default();
    let log = Arc::default();
    let (a, b) = join(
        pages.read(&ids(&[10, 11, 12]), 4, fetch(&log, false)),
        pages.read(&ids(&[11, 12, 40]), 4, fetch(&log, false)),
    )
    .await;
    assert_eq!(a.unwrap().len(), 3);
    assert_eq!(b.unwrap().len(), 3);
    assert_eq!(*log.lock().unwrap(), [(10, 13), (40, 41)]);
    assert!(pages.inflight.lock().unwrap().is_empty());
}

#[compio::test]
async fn 読んだページは読み直さない() {
    let pages = Pages::default();
    let log = Arc::default();
    pages
        .read(&ids(&[1, 2]), 4, fetch(&log, false))
        .await
        .unwrap();
    pages
        .read(&ids(&[2, 1]), 4, fetch(&log, false))
        .await
        .unwrap();
    assert_eq!(*log.lock().unwrap(), [(1, 3)]);
}

#[compio::test]
async fn 失敗した読み込みは次の読み出しで読み直す() {
    let pages = Pages::default();
    let log = Arc::default();
    let (a, b) = join(
        pages.read(&ids(&[5]), 4, fetch(&log, true)),
        pages.read(&ids(&[5]), 4, fetch(&log, true)),
    )
    .await;
    assert!(matches!(a, Err(StorageError::Corrupt)));
    assert!(matches!(b, Err(StorageError::Corrupt)));
    assert!(pages.inflight.lock().unwrap().is_empty());
    pages.read(&ids(&[5]), 4, fetch(&log, false)).await.unwrap();
    assert_eq!(*log.lock().unwrap(), [(5, 6), (5, 6)]);
}

/// `pages` から `wanted` を読み始め、読み終える前にやめる。
fn abandon(pages: &Pages, wanted: &[PageId], log: &Log) {
    let mut read = core::pin::pin!(pages.read(wanted, 4, fetch(log, false)));
    let waker = futures_util::task::noop_waker();
    assert!(
        read.as_mut()
            .poll(&mut Context::from_waker(&waker))
            .is_pending()
    );
}

#[compio::test]
async fn 途中でやめた読み出しの読み込みは残さない() {
    let pages = Pages::default();
    let log = Arc::default();
    abandon(&pages, &ids(&[7, 8]), &log);
    assert!(pages.inflight.lock().unwrap().is_empty());
    pages.read(&ids(&[7]), 4, fetch(&log, false)).await.unwrap();
    assert_eq!(*log.lock().unwrap(), [(7, 9), (7, 8)]);
}

#[compio::test]
async fn 読み始めた読み出しがやめたら待っていた読み出しが読み直す() {
    let pages = Pages::default();
    let log = Arc::default();
    let gate = Arc::new(AtomicBool::new(false));
    let first_ids = ids(&[3]);
    let waker = futures_util::task::noop_waker();
    let mut cx = Context::from_waker(&waker);
    let second_ids = ids(&[3]);
    let mut second = Box::pin(pages.read(&second_ids, 4, fetch(&log, false)));
    {
        let mut first =
            core::pin::pin!(pages.read(&first_ids, 4, gated(&log, false, Some(gate.clone()))));
        assert!(first.as_mut().poll(&mut cx).is_pending());
        assert!(second.as_mut().poll(&mut cx).is_pending());
    }
    assert_eq!(second.await.unwrap().len(), 1);
    assert_eq!(*log.lock().unwrap(), [(3, 4), (3, 4)]);
    assert!(pages.inflight.lock().unwrap().is_empty());
}

#[compio::test]
async fn 待っていた読み出しがやめても読み始めた読み出しは読み終える() {
    let pages = Pages::default();
    let log = Arc::default();
    let gate = Arc::new(AtomicBool::new(false));
    let wanted = ids(&[7]);
    let mut waiting =
        core::pin::pin!(pages.read(&wanted, 4, gated(&log, false, Some(gate.clone()))));
    let waker = futures_util::task::noop_waker();
    assert!(
        waiting
            .as_mut()
            .poll(&mut Context::from_waker(&waker))
            .is_pending()
    );
    abandon(&pages, &ids(&[7]), &log);
    gate.store(true, Ordering::Relaxed);
    assert_eq!(waiting.await.unwrap().len(), 1);
    assert_eq!(*log.lock().unwrap(), [(7, 8)]);
    assert!(pages.inflight.lock().unwrap().is_empty());
}

#[test]
fn 近いページを1つのrangeにまとめる() {
    assert_eq!(coalesce(&[1, 2, 7, 13], 4), vec![1..8, 13..14]);
    assert_eq!(coalesce(&[], 4), Vec::<Range<u64>>::new());
}
