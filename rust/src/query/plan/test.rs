use super::{Axis, MergePolicyKind, QueryPlan, QueryValue};
use crate::collection::ValueType;
use crate::query::{FalloffPattern, QueryError, ReadSync, Source};
use crate::{Error, SingleId, SpatialIdMap};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;

fn str_val(s: &str) -> QueryValue {
    QueryValue::String(Arc::from(s))
}

#[test]
fn plan_json_roundtrip_and_compile() {
    let plan = QueryPlan::Merge {
        policy: MergePolicyKind::Sum,
        lhs: Box::new(QueryPlan::Falloff {
            axis: Axis::X,
            z: 20,
            radius: 2,
            direction: None,
            pattern: FalloffPattern::Linear,
            policy: MergePolicyKind::Max,
            input: Box::new(QueryPlan::RemapOr {
                output_type: Some(ValueType::Uint32),
                table: vec![(str_val("high"), QueryValue::Int(10))],
                default: QueryValue::Int(0),
                input: Box::new(QueryPlan::Input {
                    name: String::from("labels"),
                    value_type: Some(ValueType::String),
                }),
            }),
        }),
        rhs: Box::new(QueryPlan::Input {
            name: String::from("bonus"),
            value_type: Some(ValueType::Uint32),
        }),
    };

    let json = plan.to_json().unwrap();
    let decoded = QueryPlan::from_json(&json).unwrap();
    assert_eq!(decoded, plan);

    let mut labels = SpatialIdMap::<QueryValue>::new();
    labels.insert(SingleId::new(20, 0, 100, 0).unwrap(), str_val("high"));
    let mut bonus = SpatialIdMap::<QueryValue>::new();
    bonus.insert(SingleId::new(20, 0, 101, 0).unwrap(), QueryValue::Int(5));

    let query = decoded
        .compile::<ReadSync>(&|name| match name {
            "labels" => Ok(labels.clone().query()),
            "bonus" => Ok(bonus.clone().query()),
            _ => Err(QueryError::InvalidParameter("unknown input").into()),
        })
        .unwrap();

    let out: SpatialIdMap<QueryValue> = query.get(..).collect::<Result<_, _>>().unwrap();
    assert_eq!(
        out.get(SingleId::new(20, 0, 100, 0).unwrap())
            .next()
            .unwrap()
            .1,
        &QueryValue::Int(10)
    );
    assert_eq!(
        out.get(SingleId::new(20, 0, 101, 0).unwrap())
            .next()
            .unwrap()
            .1,
        &QueryValue::Int(10)
    );
}

#[test]
fn plan_numeric_op_on_non_int_returns_type_mismatch() {
    let plan = QueryPlan::Falloff {
        axis: Axis::X,
        z: 20,
        radius: 2,
        direction: None,
        pattern: FalloffPattern::Linear,
        policy: MergePolicyKind::Sum,
        input: Box::new(QueryPlan::Input {
            name: String::from("a"),
            value_type: None,
        }),
    };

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

#[test]
fn value_type_json_roundtrip() {
    for vt in [
        ValueType::Empty,
        ValueType::Boolean,
        ValueType::Uint8,
        ValueType::Uint32,
        ValueType::Int64,
        ValueType::String,
        ValueType::Enum(vec![String::from("low"), String::from("high")]),
    ] {
        let json = serde_json::to_string(&vt).unwrap();
        let decoded: ValueType = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, vt);
    }
}
