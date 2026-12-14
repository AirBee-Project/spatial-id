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

impl ValueType {
    /// 整数の型かどうか。
    pub(crate) fn is_integer(&self) -> bool {
        matches!(
            self,
            Self::Uint8
                | Self::Uint16
                | Self::Uint32
                | Self::Uint64
                | Self::Int8
                | Self::Int16
                | Self::Int32
                | Self::Int64
        )
    }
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

impl serde::Serialize for ValueType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Empty => serializer.serialize_str("empty"),
            Self::Boolean => serializer.serialize_str("boolean"),
            Self::Uint8 => serializer.serialize_str("uint8"),
            Self::Uint16 => serializer.serialize_str("uint16"),
            Self::Uint32 => serializer.serialize_str("uint32"),
            Self::Uint64 => serializer.serialize_str("uint64"),
            Self::Int8 => serializer.serialize_str("int8"),
            Self::Int16 => serializer.serialize_str("int16"),
            Self::Int32 => serializer.serialize_str("int32"),
            Self::Int64 => serializer.serialize_str("int64"),
            Self::String => serializer.serialize_str("string"),
            Self::Enum(variants) => variants.serialize(serializer),
        }
    }
}

impl<'de> serde::Deserialize<'de> for ValueType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = ValueType;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a value type name or an array of enum variant names")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<ValueType, E> {
                match v {
                    "empty" => Ok(ValueType::Empty),
                    "boolean" => Ok(ValueType::Boolean),
                    "uint8" => Ok(ValueType::Uint8),
                    "uint16" => Ok(ValueType::Uint16),
                    "uint32" => Ok(ValueType::Uint32),
                    "uint64" => Ok(ValueType::Uint64),
                    "int8" => Ok(ValueType::Int8),
                    "int16" => Ok(ValueType::Int16),
                    "int32" => Ok(ValueType::Int32),
                    "int64" => Ok(ValueType::Int64),
                    "string" => Ok(ValueType::String),
                    _ => Err(E::unknown_variant(
                        v,
                        &[
                            "empty", "boolean", "uint8", "uint16", "uint32", "uint64", "int8",
                            "int16", "int32", "int64", "string",
                        ],
                    )),
                }
            }

            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<ValueType, A::Error> {
                let mut variants = Vec::new();
                while let Some(name) = seq.next_element::<String>()? {
                    variants.push(name);
                }
                Ok(ValueType::Enum(variants))
            }
        }

        deserializer.deserialize_any(Visitor)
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
}

macro_rules! impl_disk_value_for_int {
    ($($int:ty => $value_type:ident),* $(,)?) => {$(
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
        }
    )*};
}

impl_disk_value_for_int!(
    u8 => Uint8,
    u16 => Uint16,
    u32 => Uint32,
    u64 => Uint64,
    i8 => Int8,
    i16 => Int16,
    i32 => Int32,
    i64 => Int64,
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
}

// 外部から名前を参照できないので、DiskValue をこのクレートの型と derive マクロで実装した型だけに限れる。
// マクロからは doc に出さない crate::__private を通して参照する
pub(crate) mod sealed {
    use crate::query::plan::QueryValue;
    use alloc::string::String;
    use alloc::sync::Arc;

    /// [`DiskValue`](super::DiskValue) を実装できる型。
    ///
    /// QueryPlan の値 [`QueryValue`] との変換も持つ。バイト列を経由せずに直接変換するために、型ごとに実装する。
    pub trait Sealed {
        /// 自身を [`QueryValue`] にする。
        fn to_query_value(&self) -> QueryValue;

        /// [`QueryValue`] から自身を作る。型や範囲が合わなければ `None` を返す。
        fn from_query_value(value: &QueryValue) -> Option<Self>
        where
            Self: Sized;
    }

    impl Sealed for () {
        fn to_query_value(&self) -> QueryValue {
            QueryValue::Empty
        }

        fn from_query_value(value: &QueryValue) -> Option<Self> {
            matches!(value, QueryValue::Empty).then_some(())
        }
    }

    impl Sealed for bool {
        fn to_query_value(&self) -> QueryValue {
            QueryValue::Bool(*self)
        }

        fn from_query_value(value: &QueryValue) -> Option<Self> {
            match value {
                QueryValue::Bool(b) => Some(*b),
                _ => None,
            }
        }
    }

    macro_rules! impl_sealed_for_int {
        ($as:ident: $($t:ty),*) => {$(
            impl Sealed for $t {
                fn to_query_value(&self) -> QueryValue {
                    QueryValue::Int(i64::from(*self))
                }

                fn from_query_value(value: &QueryValue) -> Option<Self> {
                    value.$as().and_then(|n| <$t>::try_from(n).ok())
                }
            }
        )*};
    }
    impl_sealed_for_int!(as_u64: u8, u16, u32);
    impl_sealed_for_int!(as_i64: i8, i16, i32, i64);

    impl Sealed for u64 {
        fn to_query_value(&self) -> QueryValue {
            QueryValue::from(*self)
        }

        fn from_query_value(value: &QueryValue) -> Option<Self> {
            value.as_u64()
        }
    }

    impl Sealed for String {
        fn to_query_value(&self) -> QueryValue {
            QueryValue::String(Arc::from(self.as_str()))
        }

        fn from_query_value(value: &QueryValue) -> Option<Self> {
            match value {
                QueryValue::String(s) => Some(String::from(&**s)),
                _ => None,
            }
        }
    }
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
