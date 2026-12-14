use super::{PlanNode, PolicyKind, QueryValue};
use crate::collection::{DiskValue, ValueType};
use crate::query::merge_policy::{Average, Max, Sum};
use crate::query::{
    FalloffPattern, Query, QueryError, QueryStream, ReadAsync, ReadSync, Source, Template,
};
use crate::{Error, RangeId, SingleId, SpatialIdMap};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use futures_util::TryStreamExt;

fn str_val(s: &str) -> QueryValue {
    QueryValue::String(Arc::from(s))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, DiskValue)]
#[disk_value(rename_all = "lowercase")]
enum RiskLevel {
    Low,
    High,
}

/// Query::input から JSON 化して復元・バインド実行まで往復できること。
#[test]
fn query_input_to_json_and_bind_roundtrip() {
    let recipe = Query::input::<String>("labels")
        .remap_or([(String::from("high"), 10u32)], 0)
        .falloff_x(20, 2, None, FalloffPattern::Linear, Max)
        .merge(Query::input::<u32>("bonus"), Sum);

    let json = recipe.to_json().unwrap();
    let plan = Query::<u32, Template>::from_json(&json).unwrap();
    let inputs = plan.inputs().unwrap();
    assert_eq!(inputs.get("labels"), Some(&ValueType::String));
    assert_eq!(inputs.get("bonus"), Some(&ValueType::Uint32));

    let mut labels = SpatialIdMap::<String>::new();
    labels.insert(SingleId::new(20, 0, 100, 0).unwrap(), String::from("high"));
    let mut bonus = SpatialIdMap::<u32>::new();
    bonus.insert(SingleId::new(20, 0, 101, 0).unwrap(), 5);

    let query: Query<u32, ReadSync> = plan
        .bind("labels", labels)
        .bind("bonus", bonus)
        .build()
        .unwrap();
    let out: SpatialIdMap<u32> = query.get(..).collect::<Result<_, _>>().unwrap();
    assert_eq!(
        out.get(SingleId::new(20, 0, 100, 0).unwrap())
            .next()
            .unwrap()
            .1,
        &10
    );
    assert_eq!(
        out.get(SingleId::new(20, 0, 101, 0).unwrap())
            .next()
            .unwrap()
            .1,
        &10
    );
}

/// uint8 の飽和加算と falloff 半径上限が JSON 復元後も再現されること。
#[test]
fn query_uint8_saturation_and_falloff_reproduced() {
    let json = Query::input::<u8>("a")
        .merge(Query::input::<u8>("b"), Sum)
        .to_json()
        .unwrap();
    let plan = Query::<u8, Template>::from_json(&json).unwrap();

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

    // 5^4 = 625 > u8::MAX なので validate で失敗する
    let bad_falloff =
        Query::input::<u8>("a").falloff_x(20, 5, None, FalloffPattern::QuadraticIn, Max);
    assert!(bad_falloff.to_json().is_err());
}

/// DiskValue を derive した列挙型が remap_or と JSON 往復で使えること。
#[test]
fn query_enum_disk_value_json_roundtrip() {
    let json = Query::input::<RiskLevel>("risk")
        .remap_or([(RiskLevel::High, 100u32), (RiskLevel::Low, 10)], 0)
        .to_json()
        .unwrap();

    let plan = Query::<u32, Template>::from_json(&json).unwrap();
    assert_eq!(
        plan.inputs().unwrap().get("risk"),
        Some(&ValueType::Enum(vec![
            String::from("low"),
            String::from("high")
        ]))
    );

    let mut map = SpatialIdMap::<RiskLevel>::new();
    let id = SingleId::new(20, 0, 0, 0).unwrap();
    map.insert(id, RiskLevel::High);

    let out: SpatialIdMap<u32> = plan
        .bind("risk", map)
        .build::<u32>()
        .unwrap()
        .get(..)
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(out.get(id).next().unwrap().1, &100);
}

/// Query::named は評価と JSON 化の両方ができ、匿名ソースの JSON 化は失敗すること。
#[test]
fn query_named_executes_and_exports_json() {
    let mut map = SpatialIdMap::<u32>::new();
    let id = SingleId::new(20, 0, 0, 0).unwrap();
    map.insert(id, 7);

    let named = Query::named("src", map.clone()).shift_x(20, 1);
    let json = named.to_json().unwrap();
    assert!(Query::<u32, Template>::from_json(&json).is_ok());

    let out: SpatialIdMap<u32> = named.get(..).collect::<Result<_, _>>().unwrap();
    assert_eq!(
        out.get(SingleId::new(20, 0, 1, 0).unwrap())
            .next()
            .unwrap()
            .1,
        &7
    );

    let anon = map.query().shift_x(20, 1);
    assert!(anon.to_json().is_err());
}

/// 型不一致・未バインド・余剰入力・未知バージョンがエラーになること。
#[test]
fn query_plan_rejects_type_and_binding_errors() {
    let json = Query::input::<u32>("a").to_json().unwrap();
    let plan = Query::<u32, Template>::from_json(&json).unwrap();

    // 出力型不一致（from_json で V を違う型で指定）
    assert!(matches!(
        Query::<u64, Template>::from_json(&json),
        Err(Error::Query(QueryError::TypeMismatch(_)))
    ));
    // 入力型不一致
    assert!(matches!(
        plan.clone()
            .bind("a", SpatialIdMap::<String>::new())
            .build::<u32>(),
        Err(Error::Query(QueryError::TypeMismatch(_)))
    ));
    // 未バインド入力
    assert!(matches!(
        plan.clone()
            .bind("other", SpatialIdMap::<u32>::new())
            .build::<u32>(),
        Err(Error::Query(QueryError::InvalidPlan(_)))
    ));
    // 余剰入力
    assert!(matches!(
        plan.bind("a", SpatialIdMap::<u32>::new())
            .bind("extra", SpatialIdMap::<u32>::new())
            .build::<u32>(),
        Err(Error::Query(QueryError::InvalidPlan(_)))
    ));
    // 未知バージョン
    let bad_ver = json.replace("\"version\":1", "\"version\":99");
    assert!(matches!(
        Query::<u32, Template>::from_json(&bad_ver),
        Err(Error::Query(QueryError::InvalidPlan(_)))
    ));
    // u8 に Average は不可
    let avg_u8 = PlanNode::ZoomOutFxy {
        z: 19,
        policy: PolicyKind::Average,
        input: Box::new(PlanNode::Input {
            name: String::from("a"),
            value_type: Some(ValueType::Uint8),
        }),
    };
    assert!(matches!(
        avg_u8.output_type(),
        Err(Error::Query(QueryError::TypeMismatch(_)))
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

/// 同じ入力名の複数箇所参照と非同期バインドが正しく動くこと。
#[test]
fn query_plan_reuses_same_input_and_async_bind() {
    let base = Query::input::<u32>("x");
    let combined = base
        .shift_x(20, 1)
        .merge(Query::input::<u32>("x").shift_x(20, -1), Sum);

    let mut map = SpatialIdMap::<u32>::new();
    map.insert(SingleId::new(20, 0, 10, 0).unwrap(), 5);

    let query = combined
        .bind_async("x", AsyncMap(map))
        .build_async::<u32>()
        .unwrap();
    let mut fut = core::pin::pin!(query.get(..).try_collect::<SpatialIdMap<u32>>());
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let out = match Pin::as_mut(&mut fut).poll(&mut cx) {
        Poll::Ready(res) => res.unwrap(),
        Poll::Pending => panic!("AsyncMap should complete immediately"),
    };

    assert_eq!(
        out.get(SingleId::new(20, 0, 9, 0).unwrap())
            .next()
            .unwrap()
            .1,
        &5
    );
    assert_eq!(
        out.get(SingleId::new(20, 0, 11, 0).unwrap())
            .next()
            .unwrap()
            .1,
        &5
    );
}

/// 匿名クエリで非整数を数値演算に渡すと TypeMismatch になること。
#[test]
fn plan_numeric_op_on_non_int_returns_type_mismatch() {
    let plan = PlanNode::FalloffX {
        z: 20,
        radius: 2,
        direction: None,
        pattern: FalloffPattern::Linear,
        policy: PolicyKind::Sum,
        input: Box::new(PlanNode::Input {
            name: String::from("a"),
            value_type: None,
        }),
    };

    let mut map = SpatialIdMap::<QueryValue>::new();
    map.insert(SingleId::new(20, 0, 0, 0).unwrap(), str_val("not-a-number"));

    let query = plan
        .compile_value::<ReadSync>(&|_| Ok(map.clone().query()))
        .unwrap();
    let err = query
        .get(..)
        .collect::<Result<SpatialIdMap<_>, _>>()
        .unwrap_err();
    assert!(matches!(err, Error::Query(QueryError::TypeMismatch(_))));
}

/// ValueType の全バリアントが JSON と往復できること。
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

/// Template クエリに直接 zoom_out_fxy(Average) しても JSON 往復できること。
#[test]
fn query_unbound_zoom_out_average_roundtrip() {
    let json = Query::input::<u32>("a")
        .zoom_out_fxy(19, Average)
        .to_json()
        .unwrap();
    assert!(Query::<u32, Template>::from_json(&json).is_ok());
}
