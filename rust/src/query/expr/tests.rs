use crate::collection::ValueType;
use crate::error::QueryError;
use crate::query::expr::{CompiledExpr, ExprValue};
use alloc::string::ToString;
use alloc::vec;

fn compile_ok(expr: &str, input: ValueType, expected: Option<&ValueType>) -> CompiledExpr {
    CompiledExpr::compile(expr, input, expected).expect("コンパイルに成功するはず")
}

fn compile_err(expr: &str, input: ValueType, expected: Option<&ValueType>) -> QueryError {
    CompiledExpr::compile(expr, input, expected).expect_err("コンパイルエラーになるはず")
}

#[test]
fn arithmetic_and_saturation() {
    let expr = compile_ok("value + 10", ValueType::Uint8, Some(&ValueType::Uint8));
    assert_eq!(expr.eval(&ExprValue::U8(250)), ExprValue::U8(255));

    let expr = compile_ok("value - 20", ValueType::Uint8, Some(&ValueType::Uint8));
    assert_eq!(expr.eval(&ExprValue::U8(5)), ExprValue::U8(0));

    let expr = compile_ok("value * 3", ValueType::Int8, Some(&ValueType::Int8));
    assert_eq!(expr.eval(&ExprValue::I8(-60)), ExprValue::I8(-128));

    let expr = compile_ok("value DIV 0", ValueType::Int32, Some(&ValueType::Int32));
    assert_eq!(expr.eval(&ExprValue::I32(42)), ExprValue::I32(0));

    let expr = compile_ok("value / -1", ValueType::Int8, Some(&ValueType::Int8));
    assert_eq!(expr.eval(&ExprValue::I8(i8::MIN)), ExprValue::I8(i8::MAX));

    let expr = compile_ok("value % 0", ValueType::Uint32, Some(&ValueType::Uint32));
    assert_eq!(expr.eval(&ExprValue::U32(42)), ExprValue::U32(0));
}

#[test]
fn literal_inference_and_range_check() {
    // 1 + 2 = value でも value 側から Uint8 を推論できる
    let expr = compile_ok("1 + 2 = value", ValueType::Uint8, Some(&ValueType::Boolean));
    assert_eq!(expr.eval(&ExprValue::U8(3)), ExprValue::Bool(true));
    assert_eq!(expr.eval(&ExprValue::U8(4)), ExprValue::Bool(false));

    // Uint8 範囲外のリテラルはコンパイル時エラー
    assert!(matches!(
        compile_err("value = 256", ValueType::Uint8, Some(&ValueType::Boolean)),
        QueryError::InvalidExpression { .. }
    ));
    assert!(matches!(
        compile_err("value = -1", ValueType::Uint8, Some(&ValueType::Boolean)),
        QueryError::InvalidExpression { .. }
    ));

    // 符号なし整数への単項マイナスはエラー
    assert!(matches!(
        compile_err("-value", ValueType::Uint8, Some(&ValueType::Uint8)),
        QueryError::InvalidExpression { .. }
    ));

    // i64::MIN リテラル
    let expr = compile_ok(
        "value = -9223372036854775808",
        ValueType::Int64,
        Some(&ValueType::Boolean),
    );
    assert_eq!(expr.eval(&ExprValue::I64(i64::MIN)), ExprValue::Bool(true));
}

#[test]
fn enum_variant_resolution_and_errors() {
    let risk = ValueType::Enum(vec![
        "low".to_string(),
        "medium".to_string(),
        "high".to_string(),
    ]);

    let expr = compile_ok(
        "value IN ('medium', 'high')",
        risk.clone(),
        Some(&ValueType::Boolean),
    );
    assert_eq!(expr.eval(&ExprValue::Enum(0)), ExprValue::Bool(false));
    assert_eq!(expr.eval(&ExprValue::Enum(1)), ExprValue::Bool(true));
    assert_eq!(expr.eval(&ExprValue::Enum(2)), ExprValue::Bool(true));

    // 存在しないバリアント名はコンパイル時エラー
    let err = compile_err(
        "value = 'critical'",
        risk.clone(),
        Some(&ValueType::Boolean),
    );
    assert!(matches!(err, QueryError::InvalidExpression { .. }));

    // Enum の順序比較はエラー
    assert!(matches!(
        compile_err("value < 'high'", risk.clone(), Some(&ValueType::Boolean)),
        QueryError::InvalidExpression { .. }
    ));

    // 数値 -> Enum への map
    let map_to_enum = compile_ok(
        "CASE WHEN value >= 80 THEN 'high' WHEN value >= 40 THEN 'medium' ELSE 'low' END",
        ValueType::Uint8,
        Some(&risk),
    );
    assert_eq!(map_to_enum.eval(&ExprValue::U8(90)), ExprValue::Enum(2));
    assert_eq!(map_to_enum.eval(&ExprValue::U8(50)), ExprValue::Enum(1));
    assert_eq!(map_to_enum.eval(&ExprValue::U8(10)), ExprValue::Enum(0));

    // Enum -> String キャスト
    let enum_to_str = compile_ok("CAST(value AS string)", risk, Some(&ValueType::String));
    assert_eq!(
        enum_to_str.eval(&ExprValue::Enum(2)),
        ExprValue::String("high".to_string())
    );
}

#[test]
fn like_and_string_functions() {
    let expr = compile_ok(
        "LOWER(value) LIKE 'tokyo\\_%'",
        ValueType::String,
        Some(&ValueType::Boolean),
    );
    assert_eq!(
        expr.eval(&ExprValue::String("Tokyo_Station".to_string())),
        ExprValue::Bool(true)
    );
    assert_eq!(
        expr.eval(&ExprValue::String("TokyoXStation".to_string())),
        ExprValue::Bool(false)
    );

    let expr = compile_ok(
        "CONCAT('level:', value)",
        ValueType::Uint8,
        Some(&ValueType::String),
    );
    assert_eq!(
        expr.eval(&ExprValue::U8(3)),
        ExprValue::String("level:3".to_string())
    );

    let expr = compile_ok(
        "CHAR_LENGTH(value)",
        ValueType::String,
        Some(&ValueType::Uint64),
    );
    assert_eq!(
        expr.eval(&ExprValue::String("あいう".to_string())),
        ExprValue::U64(3)
    );
}

#[test]
fn case_requires_else_and_strict_cast() {
    assert!(matches!(
        compile_err(
            "CASE WHEN value > 0 THEN 1 END",
            ValueType::Int32,
            Some(&ValueType::Int32)
        ),
        QueryError::InvalidExpression { .. }
    ));

    // 飽和キャスト
    let expr = compile_ok(
        "CAST(value AS uint8)",
        ValueType::Int32,
        Some(&ValueType::Uint8),
    );
    assert_eq!(expr.eval(&ExprValue::I32(-10)), ExprValue::U8(0));
    assert_eq!(expr.eval(&ExprValue::I32(500)), ExprValue::U8(255));
}

#[test]
fn empty_type_is_rejected() {
    assert!(matches!(
        compile_err("value = 1", ValueType::Empty, Some(&ValueType::Boolean)),
        QueryError::InvalidExpression { .. }
    ));
    assert!(matches!(
        compile_err("1", ValueType::Uint8, Some(&ValueType::Empty)),
        QueryError::InvalidExpression { .. }
    ));
}
