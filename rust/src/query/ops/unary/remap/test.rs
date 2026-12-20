use crate::query::merge_policy::{Max, Sum};
use crate::query::{FalloffPattern, QueryStream, ReadAsync};
use crate::{RangeId, SingleId, Source, SpatialIdMap};
use alloc::string::String;
use alloc::vec::Vec;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use futures_util::TryStreamExt;

#[test]
fn remap_or_same_type() {
    let mut map = SpatialIdMap::<u32>::new();
    let a = SingleId::new(20, 0, 0, 0).unwrap();
    let b = SingleId::new(20, 0, 1, 0).unwrap();
    let c = SingleId::new(20, 0, 2, 0).unwrap();
    map.insert(a, 1);
    map.insert(b, 2);
    map.insert(c, 99);

    let out = map
        .query()
        .remap_or([(1, 10), (2, 20)], 0)
        .get(..)
        .collect::<Result<SpatialIdMap<_>, _>>()
        .unwrap();

    assert_eq!(out.get(a).next().unwrap().1, &10);
    assert_eq!(out.get(b).next().unwrap().1, &20);
    assert_eq!(out.get(c).next().unwrap().1, &0);
}

#[test]
fn remap_or_different_type() {
    let mut map = SpatialIdMap::<String>::new();
    let a = SingleId::new(20, 0, 0, 0).unwrap();
    let b = SingleId::new(20, 0, 1, 0).unwrap();
    let c = SingleId::new(20, 0, 2, 0).unwrap();
    map.insert(a, String::from("road"));
    map.insert(b, String::from("building"));
    map.insert(c, String::from("park"));

    let out = map
        .query()
        .remap_or(
            [
                (String::from("road"), 10u32),
                (String::from("building"), 30),
            ],
            0,
        )
        .get(..)
        .collect::<Result<SpatialIdMap<_>, _>>()
        .unwrap();

    assert_eq!(out.get(a).next().unwrap().1, &10);
    assert_eq!(out.get(b).next().unwrap().1, &30);
    assert_eq!(out.get(c).next().unwrap().1, &0);
}

#[test]
fn remap_or_duplicate_keys_last_wins() {
    let mut map = SpatialIdMap::<u32>::new();
    let a = SingleId::new(20, 0, 0, 0).unwrap();
    map.insert(a, 1);

    let out = map
        .query()
        .remap_or([(1, 10), (1, 20)], 0)
        .get(..)
        .collect::<Result<SpatialIdMap<_>, _>>()
        .unwrap();

    assert_eq!(out.get(a).next().unwrap().1, &20);
}

#[test]
fn remap_or_empty_table_uses_default() {
    let mut map = SpatialIdMap::<u32>::new();
    let a = SingleId::new(20, 0, 0, 0).unwrap();
    map.insert(a, 42);

    let out = map
        .query()
        .remap_or(core::iter::empty::<(u32, &str)>(), "fallback")
        .get(..)
        .collect::<Result<SpatialIdMap<_>, _>>()
        .unwrap();

    assert_eq!(out.get(a).next().unwrap().1, &"fallback");
}

#[test]
fn remap_or_empty_input() {
    let map = SpatialIdMap::<u32>::new();
    let out = map
        .query()
        .remap_or([(1, 10)], 0)
        .get(..)
        .collect::<Result<SpatialIdMap<_>, _>>()
        .unwrap();

    assert!(out.is_empty());
}

#[test]
fn remap_or_chained_with_other_ops() {
    let mut labels = SpatialIdMap::<&str>::new();
    let center = SingleId::new(20, 0, 100, 0).unwrap();
    labels.insert(center, "high");

    let mut bonus = SpatialIdMap::<u32>::new();
    bonus.insert(SingleId::new(20, 0, 101, 0).unwrap(), 5);

    let out = labels
        .query()
        .remap_or([("high", 10u32)], 0)
        .falloff_x(20, 2, None, FalloffPattern::Linear, Max)
        .merge(bonus.query(), Sum)
        .get(..)
        .collect::<Result<SpatialIdMap<_>, _>>()
        .unwrap();

    assert_eq!(out.get(center).next().unwrap().1, &10);
    assert_eq!(
        out.get(SingleId::new(20, 0, 101, 0).unwrap())
            .next()
            .unwrap()
            .1,
        &10
    );
}

#[test]
fn remap_or_partial_get_and_overlapping() {
    let mut map = SpatialIdMap::<u32>::new();
    let target = RangeId::new(20, 0, [0, 1], 0).unwrap();
    map.insert(target, 1);

    let query = map.query().remap_or([(1, "ok")], "ng");

    let clipped: SpatialIdMap<&str> = query
        .get(SingleId::new(20, 0, 0, 0).unwrap())
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        clipped
            .get(SingleId::new(20, 0, 0, 0).unwrap())
            .next()
            .unwrap()
            .1,
        &"ok"
    );
    assert!(
        clipped
            .get(SingleId::new(20, 0, 1, 0).unwrap())
            .next()
            .is_none()
    );

    let overlapping: SpatialIdMap<&str> = query
        .get_overlapping(SingleId::new(20, 0, 0, 0).unwrap())
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        overlapping
            .get(SingleId::new(20, 0, 1, 0).unwrap())
            .next()
            .unwrap()
            .1,
        &"ok"
    );
}

#[test]
fn remap_or_propagates_error() {
    let map = SpatialIdMap::<u32>::new();

    // 構築時エラー（無効なズームレベル）の伝播
    let build_err = map.clone().query().shift_x(31, 1).remap_or([(1, 10)], 0);
    assert!(build_err.validate().is_err());
    assert!(build_err.get(..).collect::<Result<Vec<_>, _>>().is_err());

    // validate 時エラー（shift 量が軸の範囲外）の伝播
    let validate_err = map.query().shift_x(1, 10).remap_or([(1, 10)], 0);
    assert!(validate_err.validate().is_err());
    assert!(validate_err.get(..).collect::<Result<Vec<_>, _>>().is_err());
}

struct AsyncMap<V>(SpatialIdMap<V>);

impl<V: crate::SafeValue + 'static> crate::query::SourceSealed<V> for AsyncMap<V> {
    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, V> {
        crate::query::SourceSealed::read_async(&self.0, targets)
    }
}

impl<V: crate::SafeValue + 'static> Source for AsyncMap<V> {
    type Value = V;
    type Mode = ReadAsync;
}

#[test]
fn remap_or_async_source() {
    let mut map = SpatialIdMap::<&str>::new();
    let a = SingleId::new(20, 0, 0, 0).unwrap();
    let b = SingleId::new(20, 0, 1, 0).unwrap();
    map.insert(a, "a");
    map.insert(b, "x");

    let query = AsyncMap(map).query().remap_or([("a", 1u32)], 9);
    let mut fut = core::pin::pin!(query.get(..).try_collect::<SpatialIdMap<u32>>());
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let out = match Pin::as_mut(&mut fut).poll(&mut cx) {
        Poll::Ready(res) => res.unwrap(),
        Poll::Pending => panic!("AsyncMap should complete immediately"),
    };

    assert_eq!(out.get(a).next().unwrap().1, &1);
    assert_eq!(out.get(b).next().unwrap().1, &9);
}
