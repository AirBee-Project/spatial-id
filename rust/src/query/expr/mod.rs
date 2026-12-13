//! [`DiskValue`](crate::collection::DiskValue) を対象とした MySQL 風の式言語。
//!
//! 実行前に構文解析と双方向型推論を行い、型の不一致や存在しない列挙型バリアントなどを静的に検出する。

mod ast;
mod builder;
mod compiler;
mod eval;
mod lexer;
mod parser;
#[cfg(test)]
mod tests;
mod value;

pub use builder::{
    CaseBuilder, Expr, ExprCastFrom, ExprInt, ExprOrderable, ExprSignedInt, IntoExpr, IntoOperand,
    greatest, if_else, least, lit, value, when,
};
pub use value::ExprValue;

use crate::collection::ValueType;
use crate::error::QueryError;
use eval::TypedExpr;

/// コンパイル済み（型推論・検証済み）の式。
#[derive(Debug, Clone)]
pub struct CompiledExpr {
    inner: TypedExpr,
    input_ty: ValueType,
    output_ty: ValueType,
}

impl CompiledExpr {
    pub(crate) fn from_typed(inner: TypedExpr, input_ty: ValueType, output_ty: ValueType) -> Self {
        Self {
            inner,
            input_ty,
            output_ty,
        }
    }

    /// 式文字列を解析し、入力型 `input_ty` と任意の期待出力型 `expected_output` に基づいてコンパイルする。
    pub fn compile(
        source: &str,
        input_ty: ValueType,
        expected_output: Option<&ValueType>,
    ) -> Result<Self, QueryError> {
        let ast = parser::parse(source)?;
        let (inner, output_ty) = compiler::compile(&ast, &input_ty, expected_output)?;
        Ok(Self {
            inner,
            input_ty,
            output_ty,
        })
    }

    /// 推論・確定された出力型を返す。
    pub fn output_type(&self) -> &ValueType {
        &self.output_ty
    }

    /// 型名文字列（`uint8`, `boolean`, `string` など）を [`ValueType`] に変換する。
    pub fn parse_value_type(name: &str) -> Option<ValueType> {
        parser::parse_value_type(name)
    }

    /// コンパイル済みの式を評価する。
    pub fn eval(&self, input: &ExprValue) -> ExprValue {
        debug_assert!(input.matches_type(&self.input_ty));
        self.inner.eval(input)
    }
}
