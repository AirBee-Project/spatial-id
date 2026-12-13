use crate::collection::DiskValue;
use crate::error::Error;
use crate::query::QueryError;
use crate::query::expr;
use crate::query::merge_policy::Max;
use crate::{SingleId, Source, SpatialIdMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, DiskValue)]
#[disk_value(rename_all = "lowercase")]
enum Risk {
    Low,
    Medium,
    High,
}

#[test]
fn query_filter_and_map_with_enum() {
    let mut map = SpatialIdMap::new();
    let a = SingleId::new(20, 0, 100, 0).unwrap();
    let b = SingleId::new(20, 0, 101, 0).unwrap();
    let c = SingleId::new(20, 0, 102, 0).unwrap();
    map.insert(a, 10_u8);
    map.insert(b, 50_u8);
    map.insert(c, 90_u8);

    let out: SpatialIdMap<Risk> = map
        .query()
        .filter("value >= 20")
        .map::<Risk>("CASE WHEN value >= 80 THEN 'high' ELSE 'medium' END")
        .get(..)
        .collect::<Result<_, _>>()
        .unwrap();

    assert_eq!(out.count(), 2);
    assert_eq!(out.get(a).count(), 0);
    assert_eq!(out.get(b).next().unwrap().1, &Risk::Medium);
    assert_eq!(out.get(c).next().unwrap().1, &Risk::High);

    // 変換した先からさらに別の型・別の演算へ繋げる
    let labels: SpatialIdMap<String> = out
        .query()
        .filter("value = 'high'")
        .map::<String>("CONCAT('risk=', value)")
        .shift_x(20, 1)
        .get(..)
        .collect::<Result<_, _>>()
        .unwrap();

    let shifted_c = SingleId::new(20, 0, 103, 0).unwrap();
    assert_eq!(labels.count(), 1);
    assert_eq!(labels.get(shifted_c).next().unwrap().1, "risk=high");
}

#[test]
fn query_map_validates_before_execution() {
    let map = SpatialIdMap::<u8>::new();

    let bad_filter = map.clone().query().filter("value = 300");
    assert!(matches!(
        bad_filter.validate(),
        Err(Error::Query(QueryError::InvalidExpression { .. }))
    ));

    let bad_map = map.query().map::<Risk>("'nonexistent'");
    assert!(matches!(
        bad_map.validate(),
        Err(Error::Query(QueryError::InvalidExpression { .. }))
    ));

    // map の後に merge しても動作する
    let mut m1 = SpatialIdMap::new();
    m1.insert(SingleId::new(20, 0, 10, 10).unwrap(), 5_i32);
    let mut m2 = SpatialIdMap::new();
    m2.insert(SingleId::new(20, 0, 10, 10).unwrap(), 20_i32);

    let merged: SpatialIdMap<i32> = m1
        .query()
        .map::<i32>("value * 10")
        .merge(m2.query(), Max)
        .get(..)
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        merged
            .get(SingleId::new(20, 0, 10, 10).unwrap())
            .next()
            .unwrap()
            .1,
        &50
    );
}

#[test]
fn typed_expr_filter_and_map() {
    let mut map = SpatialIdMap::new();
    let a = SingleId::new(20, 0, 100, 0).unwrap();
    let b = SingleId::new(20, 0, 101, 0).unwrap();
    let c = SingleId::new(20, 0, 102, 0).unwrap();
    map.insert(a, 10_u8);
    map.insert(b, 50_u8);
    map.insert(c, 90_u8);

    let v = expr::value::<u8>();
    let out: SpatialIdMap<Risk> = map
        .query()
        .filter(v.ge(20) & v.lt(100))
        .map(
            expr::when(v.ge(80), Risk::High)
                .when(v.ge(40), Risk::Medium)
                .otherwise(Risk::Low),
        )
        .get(..)
        .collect::<Result<_, _>>()
        .unwrap();

    assert_eq!(out.count(), 2);
    assert_eq!(out.get(b).next().unwrap().1, &Risk::Medium);
    assert_eq!(out.get(c).next().unwrap().1, &Risk::High);

    let r = expr::value::<Risk>();
    let labels: SpatialIdMap<String> = out
        .query()
        .filter(r.is_in([Risk::High]))
        .map(expr::lit("risk=".into()).concat(r.cast::<String>()))
        .get(..)
        .collect::<Result<_, _>>()
        .unwrap();

    assert_eq!(labels.count(), 1);
    assert_eq!(labels.get(c).next().unwrap().1, "risk=high");

    // 算術演算子と飽和
    let mut nums = SpatialIdMap::new();
    nums.insert(a, 200_u8);
    let doubled = nums
        .query()
        .map((v + 100_u8) / 2_u8)
        .get(..)
        .collect::<Result<SpatialIdMap<u8>, _>>()
        .unwrap();
    assert_eq!(doubled.get(a).next().unwrap().1, &127);
}
