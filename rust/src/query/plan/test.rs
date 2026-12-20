use super::{QueryPlan, QueryValue};
use crate::collection::{DiskValue, ValueType};
use crate::query::merge_policy::{Average, Max, Sum};
use crate::query::{FalloffPattern, QueryError, QueryStream, ReadAsync, ReadSync, Source};
use crate::{Error, RangeId, SingleId, SpatialIdMap};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use futures_util::TryStreamExt;

fn str_val(s: &str) -> QueryValue {
    QueryValue::String(Arc::from(s))
}

fn value_at<V: Clone + PartialEq>(map: &SpatialIdMap<V>, x: u32) -> V {
    map.get(SingleId::new(20, 0, x, 0).unwrap())
        .next()
        .unwrap()
        .1
        .clone()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, DiskValue)]
#[disk_value(rename_all = "lowercase")]
enum RiskLevel {
    Low,
    High,
}

/// JSON を往復した QueryPlan に入力を結びつけて評価できる
#[test]
fn plan_json_roundtrip_bind_and_build() {
    let plan = QueryPlan::input::<String>("labels")
        .remap_or([(String::from("high"), 10u32)], 0)
        .falloff_x(20, 2, None, FalloffPattern::Linear, Max)
        .merge(QueryPlan::input::<u32>("bonus"), Sum);
    let plan = QueryPlan::from_json(&plan.to_json().unwrap()).unwrap();
    let inputs = plan.inputs().unwrap();
    assert_eq!(inputs.get("labels"), Some(&ValueType::String));
    assert_eq!(inputs.get("bonus"), Some(&ValueType::Uint32));

    let mut labels = SpatialIdMap::<String>::new();
    labels.insert(SingleId::new(20, 0, 100, 0).unwrap(), String::from("high"));
    let mut bonus = SpatialIdMap::<u32>::new();
    bonus.insert(SingleId::new(20, 0, 101, 0).unwrap(), 5);

    let query = plan
        .bind("labels", labels)
        .bind("bonus", bonus)
        .build::<u32>()
        .unwrap();
    let out: SpatialIdMap<u32> = query.get(..).collect::<Result<_, _>>().unwrap();
    assert_eq!(value_at(&out, 100), 10);
    assert_eq!(value_at(&out, 101), 10);
}

/// u8 の飽和加算が入力の型のまま計算される
#[test]
fn plan_keeps_integer_type_saturation() {
    let plan = QueryPlan::input::<u8>("a").merge(QueryPlan::input::<u8>("b"), Sum);
    let mut a = SpatialIdMap::<u8>::new();
    let mut b = SpatialIdMap::<u8>::new();
    let id = SingleId::new(20, 0, 0, 0).unwrap();
    a.insert(id, 200);
    b.insert(id, 100);

    let out: SpatialIdMap<u8> = plan
        .bind("a", a)
        .bind("b", b)
        .build::<u8>()
        .unwrap()
        .get(..)
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(out.get(id).next().unwrap().1, &255);
}

/// derive した列挙型の値をバリアント名で変換できる
#[test]
fn plan_remaps_enum_by_variant_name() {
    let plan = QueryPlan::input::<RiskLevel>("risk")
        .remap_or([(RiskLevel::High, 100u32), (RiskLevel::Low, 10)], 0);
    assert_eq!(
        plan.inputs().unwrap().get("risk"),
        Some(&ValueType::Enum(vec![
            String::from("low"),
            String::from("high")
        ]))
    );

    let mut map = SpatialIdMap::<RiskLevel>::new();
    map.insert(SingleId::new(20, 0, 0, 0).unwrap(), RiskLevel::High);
    let out: SpatialIdMap<u32> = plan
        .bind("risk", map)
        .build::<u32>()
        .unwrap()
        .get(..)
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(value_at(&out, 0), 100);
}

/// 型の不一致と入力の過不足を build で弾く
#[test]
fn build_rejects_type_and_binding_errors() {
    let plan = QueryPlan::input::<u32>("a");
    assert!(matches!(
        plan.clone()
            .bind("a", SpatialIdMap::<u32>::new())
            .build::<u64>(),
        Err(Error::Query(QueryError::TypeMismatch(_)))
    ));
    assert!(matches!(
        plan.clone()
            .bind("a", SpatialIdMap::<String>::new())
            .build::<u32>(),
        Err(Error::Query(QueryError::TypeMismatch(_)))
    ));
    assert!(matches!(
        plan.clone()
            .bind("other", SpatialIdMap::<u32>::new())
            .build::<u32>(),
        Err(Error::Query(QueryError::UnboundInput(name))) if name == "a"
    ));
    assert!(matches!(
        plan.bind("a", SpatialIdMap::<u32>::new())
            .bind("extra", SpatialIdMap::<u32>::new())
            .build::<u32>(),
        Err(Error::Query(QueryError::UnusedInput(name))) if name == "extra"
    ));
}

/// 演算と値の型の組み合わせを output_type で弾く
#[test]
fn output_type_rejects_invalid_policy_and_merge() {
    let avg_u8 = QueryPlan::input::<u8>("a").zoom_out_fxy(19, Average);
    assert!(matches!(
        avg_u8.output_type(),
        Err(Error::Query(QueryError::TypeMismatch(_)))
    ));
    let sum_str = QueryPlan::input::<String>("a").zoom_out_fxy(19, Sum);
    assert!(matches!(
        sum_str.output_type(),
        Err(Error::Query(QueryError::TypeMismatch(_)))
    ));
    let mixed = QueryPlan::input::<u8>("a").merge(QueryPlan::input::<u16>("b"), Max);
    assert!(matches!(
        mixed.output_type(),
        Err(Error::Query(QueryError::TypeMismatch(_)))
    ));
    let conflict = QueryPlan::input::<u8>("a").merge(QueryPlan::input::<u16>("a"), Max);
    assert!(matches!(
        conflict.inputs(),
        Err(Error::Query(QueryError::InvalidPlan(_)))
    ));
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

/// 同じ名前の入力を2か所で使い、非同期で評価できる
#[test]
fn build_async_reuses_same_input() {
    let plan = QueryPlan::input::<u32>("x")
        .shift_x(20, 1)
        .merge(QueryPlan::input::<u32>("x").shift_x(20, -1), Sum);
    let mut map = SpatialIdMap::<u32>::new();
    map.insert(SingleId::new(20, 0, 10, 0).unwrap(), 5);

    let query = plan.bind_async("x", AsyncMap(map)).build::<u32>().unwrap();
    let mut fut = core::pin::pin!(query.get(..).try_collect::<SpatialIdMap<u32>>());
    let mut cx = Context::from_waker(Waker::noop());
    let Poll::Ready(out) = Pin::as_mut(&mut fut).poll(&mut cx) else {
        panic!("AsyncMap should complete immediately");
    };
    let out = out.unwrap();
    assert_eq!(value_at(&out, 9), 5);
    assert_eq!(value_at(&out, 11), 5);
}

/// 型のない入力の数値演算に文字列が来ると型エラー
#[test]
fn compile_untyped_numeric_op_rejects_string() {
    let plan = QueryPlan::Input {
        name: String::from("a"),
        value_type: None,
    }
    .falloff_x(20, 2, None, FalloffPattern::Linear, Sum);
    let mut map = SpatialIdMap::<QueryValue>::new();
    map.insert(SingleId::new(20, 0, 0, 0).unwrap(), str_val("not-a-number"));

    let query = plan
        .compile::<ReadSync>(&|_| Ok(map.clone().query()))
        .unwrap();
    let err = query
        .get(..)
        .collect::<Result<SpatialIdMap<_>, _>>()
        .unwrap_err();
    assert!(matches!(err, Error::Query(QueryError::TypeMismatch(_))));
}

/// 演算のパラメーターの誤りを build で弾く
#[test]
fn build_validates_parameters() {
    // u8 では 5^4 = 625 を表せないので、二次の減衰の計算があふれる
    let plan = QueryPlan::input::<u8>("a").falloff_x(20, 5, None, FalloffPattern::QuadraticIn, Max);
    assert!(matches!(
        plan.bind("a", SpatialIdMap::<u8>::new()).build::<u8>(),
        Err(Error::Query(QueryError::InvalidParameter(_)))
    ));
}

/// 版の違う JSON と型の誤った JSON を from_json で弾く
#[test]
fn from_json_rejects_version_and_types() {
    let json = QueryPlan::input::<u32>("a").to_json().unwrap();
    assert!(QueryPlan::from_json(&json).is_ok());
    assert!(matches!(
        QueryPlan::from_json(&json.replace("\"version\":1", "\"version\":99")),
        Err(Error::Query(QueryError::InvalidPlan(_)))
    ));
    let bad = QueryPlan::input::<String>("a")
        .zoom_out_fxy(19, Sum)
        .to_json()
        .unwrap();
    assert!(matches!(
        QueryPlan::from_json(&bad),
        Err(Error::Query(QueryError::TypeMismatch(_)))
    ));
}

/// DiskValue と QueryValue を範囲の端まで往復できる
#[test]
fn query_value_roundtrips_disk_values() {
    let big = QueryValue::from_disk(&u64::MAX);
    assert_eq!(big, QueryValue::Uint(u64::MAX));
    assert_eq!(big.to_disk::<u64>().unwrap(), u64::MAX);
    assert_eq!(
        QueryValue::from_disk(&i64::MIN).to_disk::<i64>().unwrap(),
        i64::MIN
    );
    assert_eq!(
        QueryValue::from_disk(&RiskLevel::High),
        QueryValue::String(Arc::from("high"))
    );
    assert_eq!(
        QueryValue::String(Arc::from("low"))
            .to_disk::<RiskLevel>()
            .unwrap(),
        RiskLevel::Low
    );
    assert!(QueryValue::Int(256).to_disk::<u8>().is_err());
    assert!(QueryValue::Int(-1).to_disk::<u32>().is_err());
    assert!(
        QueryValue::String(Arc::from("mid"))
            .to_disk::<RiskLevel>()
            .is_err()
    );
}

/// remapOr の型の欠けと食い違いを output_type で弾く
#[test]
fn output_type_rejects_invalid_remap() {
    let input = || alloc::boxed::Box::new(QueryPlan::input::<u8>("a"));
    let remap = |output_type, key, value, default| QueryPlan::RemapOr {
        output_type,
        table: vec![(key, value)],
        default,
        input: input(),
    };
    let int = QueryValue::Int;
    assert!(matches!(
        remap(None, int(1), int(2), int(0)).output_type(),
        Err(Error::Query(QueryError::InvalidPlan(_)))
    ));
    // キーが u8 の範囲外、値が文字列、既定値が u8 の範囲外
    let some = || Some(ValueType::Uint8);
    for plan in [
        remap(some(), int(256), int(2), int(0)),
        remap(some(), int(1), str_val("x"), int(0)),
        remap(some(), int(1), int(2), int(-1)),
    ] {
        assert!(matches!(
            plan.output_type(),
            Err(Error::Query(QueryError::TypeMismatch(_)))
        ));
    }
}

/// 型のない入力を inputs と output_type で弾く
#[test]
fn untyped_input_is_invalid_plan() {
    let plan = QueryPlan::Input {
        name: String::from("a"),
        value_type: None,
    };
    assert!(matches!(
        plan.inputs(),
        Err(Error::Query(QueryError::InvalidPlan(_)))
    ));
    assert!(matches!(
        plan.output_type(),
        Err(Error::Query(QueryError::InvalidPlan(_)))
    ));
}
