use crate::error::StorageError;
use alloc::{string::String, vec::Vec};
use core::fmt;

/// disk 形式のファイルに記録する、言語に依存しない値の型。
///
/// ファイルを作るときに書き、開くときに開こうとした型と照合する。各言語の型とバイト列は次のとおり。
///
/// | 値の型 | バイト列 | Rust の型 | TypeScript の型 |
/// |---|---|---|---|
/// | [`Empty`](Self::Empty) | 空 | `()` | `undefined` |
/// | [`Boolean`](Self::Boolean) | 1 バイト。`0` か `1` | `bool` | `boolean` |
/// | [`Uint8`](Self::Uint8)〜[`Uint64`](Self::Uint64) | ビッグエンディアン | `u8`〜`u64` | `number` |
/// | [`Int8`](Self::Int8)〜[`Int64`](Self::Int64) | ビッグエンディアン（2 の補数） | `i8`〜`i64` | `number` |
/// | [`String`](Self::String) | UTF-8 | `String` | `string` |
/// | [`Enum`](Self::Enum) | バリアントの番号 1 バイト | [`DiskValue`] を derive した列挙型 | バリアントの名前の `string` |
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ValueType {
    Empty,
    Boolean,
    Uint8,
    Uint16,
    Uint32,
    Uint64,
    Int8,
    Int16,
    Int32,
    Int64,
    String,
    /// バリアントの名前を番号の順に並べた列挙型。
    Enum(Vec<String>),
}

impl fmt::Display for ValueType {
    /// `uint8` や `enum(low, high)` のように、TypeScript で型を指定するときの名前で書く。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            ValueType::Empty => "empty",
            ValueType::Boolean => "boolean",
            ValueType::Uint8 => "uint8",
            ValueType::Uint16 => "uint16",
            ValueType::Uint32 => "uint32",
            ValueType::Uint64 => "uint64",
            ValueType::Int8 => "int8",
            ValueType::Int16 => "int16",
            ValueType::Int32 => "int32",
            ValueType::Int64 => "int64",
            ValueType::String => "string",
            ValueType::Enum(variants) => return write!(f, "enum({})", variants.join(", ")),
        };
        f.write_str(name)
    }
}

/// disk 形式の SpatialIdMap に入れられる値。値とバイト列を相互に変換する。
///
/// [`ValueType`] の表の型だけが実装する。列挙型は同じ名前の derive マクロで実装でき、
/// バリアントの名前の一覧を [`ValueType::Enum`] としてファイルを作るときに記録し、値はバリアントの番号で書く。一覧はあとで変えない。
/// 開くときはバリアントを名前で対応させるので、ファイルのバリアントをすべて持つ型なら、並びが違っても、バリアントを足しても開ける。
/// ただし、足したバリアントの値はそのファイルに書けない。属性はマクロの説明にある。
///
/// ```
/// use spatial_id::collection::{DiskValue, ValueType};
///
/// #[derive(Clone, DiskValue)]
/// #[disk_value(rename_all = "lowercase")]
/// enum Risk {
///     Low,
///     #[disk_value(rename = "very-high")]
///     VeryHigh,
/// }
///
/// assert_eq!(Risk::value_type(), ValueType::Enum(vec!["low".into(), "very-high".into()]));
/// ```
pub trait DiskValue: Clone + sealed::Sealed {
    /// ファイルに記録し、別の型で開こうとしたときに見つけるための値の型。
    fn value_type() -> ValueType;

    /// 自身のバイト列を返す。
    /// disk の `SpatialIdMap::MAX_VALUE_LEN` バイトを超える値は、書き込むときに [`StorageError::ValueTooLarge`] になる。
    fn encode(&self) -> impl AsRef<[u8]>;

    /// [`encode`](Self::encode) の逆。値として不正なバイト列なら [`StorageError::Corrupt`] を返す。
    fn decode(bytes: &[u8]) -> Result<Self, StorageError>;

    #[doc(hidden)]
    fn to_expr_value(&self) -> crate::query::expr::ExprValue;

    #[doc(hidden)]
    fn from_expr_value(value: crate::query::expr::ExprValue) -> Option<Self>;
}

impl DiskValue for () {
    fn value_type() -> ValueType {
        ValueType::Empty
    }

    fn encode(&self) -> impl AsRef<[u8]> {
        []
    }

    fn decode(bytes: &[u8]) -> Result<Self, StorageError> {
        if bytes.is_empty() {
            Ok(())
        } else {
            Err(StorageError::Corrupt)
        }
    }

    fn to_expr_value(&self) -> crate::query::expr::ExprValue {
        crate::query::expr::ExprValue::Empty
    }

    fn from_expr_value(value: crate::query::expr::ExprValue) -> Option<Self> {
        matches!(value, crate::query::expr::ExprValue::Empty).then_some(())
    }
}

macro_rules! impl_disk_value_for_int {
    ($($int:ty => $value_type:ident => $expr_variant:ident),* $(,)?) => {$(
        impl DiskValue for $int {
            fn value_type() -> ValueType {
                ValueType::$value_type
            }

            fn encode(&self) -> impl AsRef<[u8]> {
                self.to_be_bytes()
            }

            fn decode(bytes: &[u8]) -> Result<Self, StorageError> {
                bytes
                    .try_into()
                    .map(<$int>::from_be_bytes)
                    .map_err(|_| StorageError::Corrupt)
            }

            fn to_expr_value(&self) -> crate::query::expr::ExprValue {
                crate::query::expr::ExprValue::$expr_variant(*self)
            }

            fn from_expr_value(value: crate::query::expr::ExprValue) -> Option<Self> {
                match value {
                    crate::query::expr::ExprValue::$expr_variant(v) => Some(v),
                    _ => None,
                }
            }
        }
    )*};
}

impl_disk_value_for_int!(
    u8 => Uint8 => U8,
    u16 => Uint16 => U16,
    u32 => Uint32 => U32,
    u64 => Uint64 => U64,
    i8 => Int8 => I8,
    i16 => Int16 => I16,
    i32 => Int32 => I32,
    i64 => Int64 => I64,
);

impl DiskValue for bool {
    fn value_type() -> ValueType {
        ValueType::Boolean
    }

    fn encode(&self) -> impl AsRef<[u8]> {
        [u8::from(*self)]
    }

    fn decode(bytes: &[u8]) -> Result<Self, StorageError> {
        match bytes {
            [0] => Ok(false),
            [1] => Ok(true),
            _ => Err(StorageError::Corrupt),
        }
    }

    fn to_expr_value(&self) -> crate::query::expr::ExprValue {
        crate::query::expr::ExprValue::Bool(*self)
    }

    fn from_expr_value(value: crate::query::expr::ExprValue) -> Option<Self> {
        match value {
            crate::query::expr::ExprValue::Bool(v) => Some(v),
            _ => None,
        }
    }
}

impl DiskValue for String {
    fn value_type() -> ValueType {
        ValueType::String
    }

    fn encode(&self) -> impl AsRef<[u8]> {
        self.as_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, StorageError> {
        String::from_utf8(bytes.to_vec()).map_err(|_| StorageError::Corrupt)
    }

    fn to_expr_value(&self) -> crate::query::expr::ExprValue {
        crate::query::expr::ExprValue::String(self.clone())
    }

    fn from_expr_value(value: crate::query::expr::ExprValue) -> Option<Self> {
        match value {
            crate::query::expr::ExprValue::String(v) => Some(v),
            _ => None,
        }
    }
}

// 外部から名前を参照できないので、DiskValue をこのクレートの型と derive マクロで実装した型だけに限れる。
// マクロからは doc に出さない crate::__private を通して参照する
pub(crate) mod sealed {
    pub trait Sealed {}

    macro_rules! impl_sealed {
        ($($t:ty),*) => {$(impl Sealed for $t {})*};
    }
    impl_sealed!(
        (),
        bool,
        u8,
        u16,
        u32,
        u64,
        i8,
        i16,
        i32,
        i64,
        alloc::string::String
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::DiskValue;
    use alloc::{string::ToString, vec};

    #[derive(Clone, DiskValue)]
    #[allow(non_camel_case_types)]
    enum Keyword {
        r#Type,
        #[disk_value(rename = "other")]
        Other,
    }

    /// derive は識別子から r# を外して名前にし、rename を優先する。
    #[test]
    fn derive_names_variants() {
        assert_eq!(
            Keyword::value_type(),
            ValueType::Enum(vec!["Type".to_string(), "other".to_string()])
        );
    }

    #[test]
    fn display_writes_type_names() {
        assert_eq!(ValueType::Uint8.to_string(), "uint8");
        assert_eq!(
            ValueType::Enum(vec!["low".to_string(), "high".to_string()]).to_string(),
            "enum(low, high)"
        );
    }
}
