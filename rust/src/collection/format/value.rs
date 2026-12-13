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
/// | [`Enum`](Self::Enum) | バリアントの番号 1 バイト | [`DiskEnum`] を実装した型 | バリアントの名前の `string` |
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
/// [`ValueType`] の表の型だけが実装する。列挙型は [`DiskEnum`] を実装すると使える。
pub trait DiskValue: Clone + sealed::Sealed {
    /// ファイルに記録し、別の型で開こうとしたときに見つけるための値の型。
    fn value_type() -> ValueType;

    /// 自身のバイト列を返す。
    /// disk の `SpatialIdMap::MAX_VALUE_LEN` バイトを超える値は、書き込むときに [`StorageError::ValueTooLarge`] になる。
    fn encode(&self) -> impl AsRef<[u8]>;

    /// [`encode`](Self::encode) の逆。値として不正なバイト列なら [`StorageError::Corrupt`] を返す。
    fn decode(bytes: &[u8]) -> Result<Self, StorageError>;
}

/// disk 形式のファイルに値として入れられる、バリアントの一覧が決まった列挙型。
///
/// 実装すると [`DiskValue`] になり、バリアントの名前の一覧を [`ValueType::Enum`] としてファイルに記録する。
/// ふつうは同じ名前の derive マクロで実装する。属性はマクロの説明にある。
///
/// ```
/// use spatial_id::collection::DiskEnum;
///
/// #[derive(Clone, PartialEq, DiskEnum)]
/// #[disk_enum(rename_all = "lowercase")]
/// enum Risk {
///     Low,
///     #[disk_enum(rename = "very-high")]
///     VeryHigh,
/// }
///
/// let names: Vec<_> = Risk::VARIANTS.iter().map(|(_, name)| *name).collect();
/// assert_eq!(names, ["low", "very-high"]);
/// ```
pub trait DiskEnum: Clone + PartialEq + 'static {
    /// すべてのバリアントと、その名前の組。
    ///
    /// 並び順の番号を値のバイト列にするので、ファイルを作ったあとに並びや名前を変えると別の値の型になる。
    /// バリアントは 256 個まで、名前は 1 つ 255 バイトまでで、名前は重複させない。
    const VARIANTS: &'static [(Self, &'static str)];
}

impl<E: DiskEnum> DiskValue for E {
    fn value_type() -> ValueType {
        ValueType::Enum(E::VARIANTS.iter().map(|(_, name)| (*name).into()).collect())
    }

    /// # Panics
    ///
    /// 自身が [`DiskEnum::VARIANTS`] に含まれていないとき。
    fn encode(&self) -> impl AsRef<[u8]> {
        const { assert!(E::VARIANTS.len() <= 1 << u8::BITS) };
        let index = E::VARIANTS
            .iter()
            .position(|(variant, _)| variant == self)
            .expect("DiskEnum::VARIANTS に含まれていない値は書き込めない");
        [index as u8]
    }

    fn decode(bytes: &[u8]) -> Result<Self, StorageError> {
        match bytes {
            [index] => E::VARIANTS
                .get(usize::from(*index))
                .map(|(variant, _)| variant.clone())
                .ok_or(StorageError::Corrupt),
            _ => Err(StorageError::Corrupt),
        }
    }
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

// 外部から名前を参照できないので、DiskValue をこのクレートの型と DiskEnum だけに限れる
mod sealed {
    pub trait Sealed {}

    impl<E: super::DiskEnum> Sealed for E {}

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
