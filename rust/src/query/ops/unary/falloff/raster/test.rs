use super::{MAX_CELLS, Step, from_i64, ratio, supports, to_i64, try_run};
use crate::id::helpers::Side;
use crate::query::merge_policy::{Max, MergePolicy, Min, Sum};
use crate::query::ops::unary::falloff::{Attenuator, Falloff, FalloffAxis, FalloffPattern};
use crate::query::{QueryIter, SafeValue, Source};
use crate::{Error, FlexId, SpatialIdMap, ZoomLevel};
use alloc::vec;
use alloc::vec::Vec;
use core::convert::TryFrom;
use core::fmt::Debug;
use core::ops::{Add, Div, Mul, Rem, Sub};
use proptest::prelude::*;

/// falloff の値として使える型。
trait Value:
    SafeValue
    + Debug
    + 'static
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + TryFrom<u64>
    + Ord
{
}

impl<T> Value for T where
    T: SafeValue
        + Debug
        + 'static
        + Add<Output = T>
        + Sub<Output = T>
        + Mul<Output = T>
        + Div<Output = T>
        + Rem<Output = T>
        + TryFrom<u64>
        + Ord
{
}

fn step(axis: FalloffAxis, z: u8, radius: u32, direction: Option<Side>) -> Step {
    Step {
        axis,
        z,
        radius,
        direction,
        pattern: FalloffPattern::Linear,
    }
}

fn items<V: Clone + PartialEq>(table: &SpatialIdMap<V>) -> Vec<(FlexId, V)> {
    table
        .iter()
        .flex_ids()
        .map(|(id, v)| (id, v.clone()))
        .collect()
}

/// 木の経路で `steps` を順に掛ける。
fn tree<V: Value, P: MergePolicy<V>>(steps: &[Step], table: SpatialIdMap<V>) -> SpatialIdMap<V> {
    let mut table = table;
    for s in steps {
        let op = Falloff::<P>::new(s.axis, s.z, s.radius, s.direction, s.pattern).unwrap();
        table = op
            .run_tree(table.into())
            .unwrap()
            .collect::<Result<SpatialIdMap<V>, Error>>()
            .unwrap();
    }
    table
}

/// ラスターの経路で求められる段まで求め、残りを木の経路で続けた結果と、ラスターの経路で求めた段の数を返す。
fn raster<V: Value, P: MergePolicy<V>>(
    steps: &[Step],
    table: &SpatialIdMap<V>,
    cap: usize,
) -> (Vec<(FlexId, V)>, Option<usize>) {
    match try_run::<V, P>(steps, items(table), cap) {
        Ok((partial, done)) => (items(&tree::<V, P>(&steps[done..], partial)), Some(done)),
        Err(back) => {
            assert_eq!(back, items(table), "求められないときは入力をそのまま返す");
            (items(&tree::<V, P>(steps, table.clone())), None)
        }
    }
}

/// ラスターの経路を通した結果が木の経路と一致することを確かめ、ラスターの経路で求めた段の数を返す。
fn assert_same<V: Value, P: MergePolicy<V>>(
    steps: &[Step],
    table: &SpatialIdMap<V>,
    cap: usize,
) -> Option<usize> {
    let expected = items(&tree::<V, P>(steps, table.clone()));
    let (actual, done) = raster::<V, P>(steps, table, cap);
    assert_eq!(actual, expected);
    done
}

fn single<V: Clone + PartialEq>(id: FlexId, value: V) -> SpatialIdMap<V> {
    let mut table = SpatialIdMap::new();
    table.insert(id, value);
    table
}

#[test]
fn ratio_matches_attenuator() {
    for pattern in [
        FalloffPattern::Linear,
        FalloffPattern::QuadraticIn,
        FalloffPattern::QuadraticOut,
    ] {
        for r in 1..=7u32 {
            let attenuator = Attenuator::<i64>::new(r, pattern).unwrap();
            for d in 0..=r {
                let (num, den) = ratio(pattern, r, d);
                for value in -60..=60i64 {
                    assert_eq!(attenuator.attenuate(&value, d), value * num / den);
                }
            }
        }
    }
}

#[test]
fn values_round_trip_through_i64() {
    assert_eq!(to_i64(&-5i8), Some(-5));
    assert_eq!(to_i64(&u32::MAX), Some(i64::from(u32::MAX)));
    assert_eq!(to_i64(&u64::MAX), None);
    assert_eq!(to_i64(&1.5f64), None);
    assert_eq!(from_i64::<u16>(300), 300u16);
    assert_eq!(from_i64::<isize>(-7), -7isize);
}

#[test]
fn supports_only_max_and_min_on_integers() {
    assert!(supports::<u32, Max>());
    assert!(supports::<i64, Min>());
    assert!(!supports::<u32, Sum>());
    assert!(!supports::<f64, Max>());
}

#[test]
fn single_step_matches_hand_computed_values() {
    let table = single(FlexId::new(20, 5, 20, 1000, 20, 7).unwrap(), 10i32);
    let steps = [step(FalloffAxis::X, 20, 2, None)];
    let (out, done) = try_run::<i32, Max>(&steps, items(&table), MAX_CELLS).unwrap();
    assert_eq!(done, 1);
    let row: Vec<(u32, i32)> = out
        .iter()
        .single_ids_at_zoom(20)
        .map(Result::unwrap)
        .map(|(id, v)| (id.x(), *v))
        .collect();
    assert_eq!(
        row,
        vec![(998, 0), (999, 5), (1000, 10), (1001, 5), (1002, 0)]
    );
}

/// 軸の端へ届く falloff は、木の経路と一致させられないのでラスターの経路では求めない。
#[test]
fn edges_fall_back_to_tree() {
    let z = ZoomLevel::new(20).unwrap();
    let cases = [
        (
            FlexId::new(20, z.f_max(), 20, 100, 20, 100).unwrap(),
            step(FalloffAxis::F, 20, 2, Some(Side::Upper)),
        ),
        (
            FlexId::new(20, z.f_min(), 20, 100, 20, 100).unwrap(),
            step(FalloffAxis::F, 20, 2, None),
        ),
        (
            FlexId::new(20, 0, 20, 100, 20, 0).unwrap(),
            step(FalloffAxis::Y, 20, 2, Some(Side::Lower)),
        ),
        (
            FlexId::new(20, 0, 20, 100, 20, z.xy_max()).unwrap(),
            step(FalloffAxis::Y, 20, 2, None),
        ),
        // 経度 ±180 度をまたぐ
        (
            FlexId::new(20, 0, 20, 0, 20, 100).unwrap(),
            step(FalloffAxis::X, 20, 2, None),
        ),
        (
            FlexId::new(20, 0, 20, z.xy_max(), 20, 100).unwrap(),
            step(FalloffAxis::X, 22, 3, Some(Side::Upper)),
        ),
    ];
    for (id, s) in cases {
        let table = single(id, 40u32);
        assert_eq!(assert_same::<u32, Max>(&[s], &table, MAX_CELLS), None);
    }
}

#[test]
fn edge_on_other_axis_still_uses_raster() {
    let table = single(FlexId::new(20, 0, 20, 100, 20, 0).unwrap(), 40u32);
    let steps = [step(FalloffAxis::X, 20, 2, None)];
    assert_eq!(assert_same::<u32, Max>(&steps, &table, MAX_CELLS), Some(1));
}

/// まとめた演算子はラスターの経路で求められない段だけを木の経路で求め、次の段からまたラスターの経路を試す。
#[test]
fn chain_falls_back_only_for_the_step_at_an_edge() {
    // Y の南端にあるので、Y の falloff だけが端へ届く
    let table = single(FlexId::new(20, 0, 20, 100, 20, 0).unwrap(), 40u32);
    let steps = [
        step(FalloffAxis::X, 20, 2, None),
        step(FalloffAxis::Y, 20, 2, None),
        step(FalloffAxis::X, 20, 2, None),
    ];
    let Ok((_, done)) = try_run::<u32, Max>(&steps, items(&table), MAX_CELLS) else {
        panic!("最初の段はラスターの経路で求められる");
    };
    assert_eq!(done, 1);
    let case = Case {
        negative_f: false,
        pieces: Vec::new(),
        steps: steps.to_vec(),
    };
    assert_chain_same(&case, &table, || Max);
}

#[test]
fn time_segments_fall_back_to_tree() {
    let id = FlexId::new(20, 5, 20, 100, 20, 100)
        .unwrap()
        .time_with_segment(25, 7)
        .unwrap();
    let table = single(id, 40u32);
    let steps = [step(FalloffAxis::X, 20, 2, None)];
    assert_eq!(assert_same::<u32, Max>(&steps, &table, MAX_CELLS), None);
}

/// 値が `i64` に収まらないか、途中の積が `i64` に収まらなければ木の経路で求める。
#[test]
fn large_values_fall_back_to_tree() {
    let id = FlexId::new(20, 5, 20, 100, 20, 100).unwrap();
    let steps = [step(FalloffAxis::X, 20, 3, None)];
    let table = single(id, u64::MAX - 5);
    assert_eq!(assert_same::<u64, Max>(&steps, &table, MAX_CELLS), None);
    let table = single(id, i64::MAX / 2);
    assert_eq!(assert_same::<i64, Min>(&steps, &table, MAX_CELLS), None);

    // 2 次の減衰で半径が 46340 を超えると、割合の分母 r² が i32 に収まらない
    let table = single(id, 7i64);
    let mut wide = step(FalloffAxis::X, 20, 46341, None);
    wide.pattern = FalloffPattern::QuadraticIn;
    assert!(Attenuator::<i64>::new(wide.radius, wide.pattern).is_ok());
    assert!(try_run::<i64, Max>(&[wide], items(&table), MAX_CELLS).is_err());
}

/// `i32` に収まらない値や `i32::MIN` は、`i64` のセルで求める。
#[test]
fn values_outside_i32_cells_use_i64_cells() {
    let id = FlexId::new(20, 5, 20, 100, 20, 100).unwrap();
    let steps = [step(FalloffAxis::Y, 20, 3, None)];
    let table = single(id, i32::MIN);
    assert_eq!(assert_same::<i32, Max>(&steps, &table, MAX_CELLS), Some(1));
    let table = single(id, u32::MAX);
    assert_eq!(assert_same::<u32, Min>(&steps, &table, MAX_CELLS), Some(1));
}

#[test]
fn cap_stops_raster_path_midway() {
    let table = single(FlexId::new(20, 5, 20, 1000, 20, 1000).unwrap(), 40u32);
    let steps = [
        step(FalloffAxis::X, 20, 1, None),
        // Y を 20 から 30 へ細かくすると 2^10 倍のセルになる
        step(FalloffAxis::Y, 30, 1, None),
    ];
    assert_eq!(assert_same::<u32, Max>(&steps, &table, 1 << 20), Some(1));
    assert_eq!(assert_same::<u32, Max>(&steps, &table, 0), None);
}

#[test]
fn coarse_dimension_keeps_tiles_small() {
    let mut table = SpatialIdMap::new();
    table.insert(FlexId::new(24, 5, 3, 1, 24, 1000).unwrap(), 30u32);
    table.insert(FlexId::new(24, 6, 3, 1, 24, 1001).unwrap(), 50u32);
    let steps = [
        step(FalloffAxis::F, 24, 3, None),
        step(FalloffAxis::Y, 24, 2, Some(Side::Upper)),
    ];
    assert_eq!(assert_same::<u32, Max>(&steps, &table, MAX_CELLS), Some(2));
}

#[test]
fn empty_input_and_zero_radius() {
    let empty = SpatialIdMap::<u32>::new();
    let steps = [step(FalloffAxis::X, 20, 2, None)];
    assert_eq!(assert_same::<u32, Max>(&steps, &empty, MAX_CELLS), Some(1));

    let table = single(FlexId::new(20, 5, 20, 100, 20, 100).unwrap(), 40u32);
    let steps = [step(FalloffAxis::X, 20, 0, None)];
    assert_eq!(assert_same::<u32, Max>(&steps, &table, MAX_CELLS), None);
}

/// 入力の要素。各次元のズームと、原点からのずれ。
#[derive(Debug, Clone)]
struct Piece {
    zoom: [u8; 3],
    offset: [i64; 3],
    value: i64,
}

#[derive(Debug, Clone)]
struct Case {
    negative_f: bool,
    pieces: Vec<Piece>,
    steps: Vec<Step>,
}

fn arb_case() -> impl Strategy<Value = Case> {
    let piece = (
        prop::array::uniform3(17u8..=21),
        prop::array::uniform3(0i64..6),
        any::<i64>(),
    )
        .prop_map(|(zoom, offset, value)| Piece {
            zoom,
            offset,
            value,
        });
    let step = (0usize..3, 16u8..=23, 0u32..=4, 0usize..3, 0usize..3).prop_map(
        |(axis, z, radius, direction, pattern)| Step {
            axis: [FalloffAxis::F, FalloffAxis::X, FalloffAxis::Y][axis],
            z,
            radius,
            direction: [None, Some(Side::Lower), Some(Side::Upper)][direction],
            pattern: [
                FalloffPattern::Linear,
                FalloffPattern::QuadraticIn,
                FalloffPattern::QuadraticOut,
            ][pattern],
        },
    );
    (
        any::<bool>(),
        prop::collection::vec(piece, 1..=10),
        prop::collection::vec(step, 1..=3),
    )
        .prop_map(|(negative_f, pieces, steps)| Case {
            negative_f,
            pieces,
            steps,
        })
}

/// `case` の入力を作る。要素はズーム 20 の原点の近くに置き、重なれば後の要素で上書きする。
fn build<V: Value>(case: &Case, value: impl Fn(i64) -> V) -> SpatialIdMap<V> {
    let origin = [
        if case.negative_f { -300 } else { 300 },
        (1 << 19) + 12345,
        (1 << 18) + 777,
    ];
    let mut table = SpatialIdMap::new();
    for piece in &case.pieces {
        let index: [i64; 3] = core::array::from_fn(|k| {
            let z = piece.zoom[k];
            let base = if z <= 20 {
                origin[k] >> (20 - z)
            } else {
                origin[k] << (z - 20)
            };
            base + piece.offset[k]
        });
        let id = FlexId::new(
            piece.zoom[0],
            index[0] as i32,
            piece.zoom[1],
            index[1] as u32,
            piece.zoom[2],
            index[2] as u32,
        )
        .unwrap();
        table.insert(id, value(piece.value));
    }
    table
}

/// `steps` を公開 API の falloff として続けて書いた Query を作る。続く段は 1 つの演算子にまとまる。
fn chain_query<V: Value, P: MergePolicy<V>>(
    steps: &[Step],
    table: SpatialIdMap<V>,
    policy: impl Fn() -> P,
) -> crate::query::Query<V> {
    steps.iter().fold(table.query(), |q, s| {
        let (z, r, d, p) = (s.z, s.radius, s.direction, s.pattern);
        match s.axis {
            FalloffAxis::F => q.falloff_f(z, r, d, p, policy()),
            FalloffAxis::X => q.falloff_x(z, r, d, p, policy()),
            FalloffAxis::Y => q.falloff_y(z, r, d, p, policy()),
        }
    })
}

/// まとめた演算子の結果が全体でも一部の範囲でも、木の経路で段ごとに求めた結果と一致することを確かめる。
fn assert_chain_same<V: Value, P: MergePolicy<V>>(
    case: &Case,
    table: &SpatialIdMap<V>,
    policy: impl Fn() -> P,
) {
    let expected = tree::<V, P>(&case.steps, table.clone());
    let query = chain_query(&case.steps, table.clone(), policy);
    let all: SpatialIdMap<V> = query.get(..).collect::<Result<_, _>>().unwrap();
    assert_eq!(items(&all), items(&expected));

    // 原点を含むズーム 18 の範囲だけを求めても、入力に要る範囲を段の逆順に戻すので一致する
    let f = if case.negative_f { -75 } else { 75 };
    let target = FlexId::new(
        18,
        f,
        18,
        ((1 << 19) + 12345) >> 2,
        18,
        ((1 << 18) + 777) >> 2,
    )
    .unwrap();
    let part: SpatialIdMap<V> = query.get(target).collect::<Result<_, _>>().unwrap();
    let clipped: SpatialIdMap<V> = expected
        .get(target)
        .flex_ids()
        .map(|(id, v)| (id, v.clone()))
        .collect();
    assert_eq!(items(&part), items(&clipped));
}

fn check_case<V: Value>(case: &Case, value: impl Fn(i64) -> V)
where
    Max: MergePolicy<V>,
    Min: MergePolicy<V>,
{
    // 半径が値の型に収まらない段は、どちらの経路でも同じエラーになるので比べない
    if case
        .steps
        .iter()
        .any(|s| Attenuator::<V>::new(s.radius, s.pattern).is_err())
    {
        return;
    }
    let table = build(case, value);
    assert_same::<V, Max>(&case.steps, &table, MAX_CELLS);
    assert_same::<V, Min>(&case.steps, &table, MAX_CELLS);
    assert_chain_same(case, &table, || Max);
    assert_chain_same(case, &table, || Min);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// ラスターの経路を通した結果は、どの値の型・集約規則・段の並びでも木の経路と一致する。
    /// 公開 API で続けて書き、1 つの演算子にまとめた場合も同じ。
    #[test]
    fn raster_matches_tree(case in arb_case()) {
        check_case(&case, |v| v.rem_euclid(256) as u8);
        check_case(&case, |v| (v.rem_euclid(2001) - 1000) as i32);
        check_case(&case, |v| v as u32);
        check_case(&case, |v| v % 1_000_000_000_000);
    }
}

/// `Falloff` を演算子として直接動かしても、木の経路と同じ結果になる。
#[test]
fn query_iter_round_trip() {
    let table = single(FlexId::new(20, 5, 20, 1000, 20, 7).unwrap(), 10u32);
    let op = Falloff::<Max>::new(FalloffAxis::X, 20, 2, None, FalloffPattern::Linear).unwrap();
    let out: SpatialIdMap<u32> =
        crate::query::UnaryOperator::run(&op, QueryIter::from(table.clone()))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
    assert_eq!(
        items(&out),
        items(&tree::<u32, Max>(&[op.raster_step()], table))
    );
}
