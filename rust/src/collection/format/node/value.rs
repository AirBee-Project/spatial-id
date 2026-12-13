use super::Node;
use crate::StorageError;
use crate::collection::format::{DiskValue, ValueType};
use alloc::{boxed::Box, string::String, vec::Vec};

/// Node が持つ、エンコードした [`MAX_LEN`](Self::MAX_LEN) バイト以下の値のバイト列。一致の判定はバイト列で行う。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EncodedValue(Box<[u8]>);

impl EncodedValue {
    /// [`DiskValue::encode`] が書くバイト列の最大長。
    pub(crate) const MAX_LEN: usize = 128;

    fn encode<V: DiskValue>(value: &V) -> Result<Self, StorageError> {
        let bytes = value.encode();
        let bytes = bytes.as_ref();
        if bytes.len() > Self::MAX_LEN {
            return Err(StorageError::ValueTooLarge);
        }
        Ok(EncodedValue(bytes.into()))
    }

    pub(crate) fn from_bytes(bytes: &[u8]) -> Self {
        debug_assert!(bytes.len() <= Self::MAX_LEN);
        EncodedValue(bytes.into())
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// 型の値とファイルに記録する [`EncodedValue`] との変換。
///
/// 列挙型では、ファイルに記録したバリアントの名前の一覧で番号の意味が決まる。型のバリアントとは名前で対応させるので、
/// 型のバリアントの並びはファイルと違ってよい。
#[derive(Debug)]
pub(crate) struct ValueCodec {
    /// ファイルに記録する値の型。列挙型なら、型にあってファイルにないバリアントを末尾に足してある。
    file_type: ValueType,
    /// 列挙型の、型の番号からファイルの番号への表。表にない番号は書けない。
    to_file: Box<[u8]>,
    /// [`to_file`](Self::to_file) の逆の表。
    to_type: Box<[u8]>,
}

impl ValueCodec {
    /// 値の型が `found` のファイルを、値の型 `expected` で読み書きする。`expected` が [`None`] なら、列挙型のファイルをその一覧のまま読み書きする。
    ///
    /// 列挙型どうしなら、ファイルのバリアントがすべて `expected` にあれば読み書きできる。
    /// ほかの値の型は一致しなければならない。読み書きできなければ [`StorageError::ValueTypeMismatch`] を、
    /// `expected` をファイルに記録できなければ [`StorageError::Incompatible`] を返す。
    pub(crate) fn new(
        found: ValueType,
        expected: Option<&ValueType>,
    ) -> Result<Self, StorageError> {
        let expected = match (expected, &found) {
            (Some(expected), _) => expected.clone(),
            (None, ValueType::Enum(_)) => found.clone(),
            (None, _) => {
                return Err(StorageError::ValueTypeMismatch {
                    expected: ValueType::Enum(Vec::new()),
                    found,
                });
            }
        };
        let expected = &expected;
        if !expected.is_recordable() {
            return Err(StorageError::Incompatible);
        }
        let mismatch = |found| StorageError::ValueTypeMismatch {
            expected: expected.clone(),
            found,
        };
        let (ValueType::Enum(file), ValueType::Enum(names)) = (&found, expected) else {
            if found != *expected {
                return Err(mismatch(found));
            }
            return Ok(ValueCodec {
                file_type: found,
                to_file: Box::default(),
                to_type: Box::default(),
            });
        };
        if !file.iter().all(|name| names.contains(name)) {
            return Err(mismatch(found));
        }
        let merged: Vec<_> = file
            .iter()
            .chain(names.iter().filter(|name| !file.contains(name)))
            .cloned()
            .collect();
        // merged は記録できる names の並べ替えなので、番号は u8 に収まる
        let position = |list: &[_], name| list.iter().position(|n| n == name).map(|i| i as u8);
        let to_file = names
            .iter()
            .filter_map(|name| position(&merged, name))
            .collect();
        let to_type = merged
            .iter()
            .filter_map(|name| position(names, name))
            .collect();
        Ok(ValueCodec {
            file_type: ValueType::Enum(merged),
            to_file,
            to_type,
        })
    }

    /// ファイルに記録する値の型。
    pub(crate) fn file_type(&self) -> &ValueType {
        &self.file_type
    }

    /// ファイルに記録する列挙型のバリアントの名前を、ファイルの番号の順に並べたもの。列挙型でなければ空。
    pub(crate) fn variants(&self) -> &[String] {
        match &self.file_type {
            ValueType::Enum(names) => names,
            _ => &[],
        }
    }

    // 列挙型の値は 1 バイトのバリアントの番号なので、そのバイトだけを表で読み替える。
    // 表にない番号は、並びが同じでも通さない。u8 で開いたときは型が範囲を確かめないため

    pub(crate) fn encode<V: DiskValue>(&self, value: &V) -> Result<EncodedValue, StorageError> {
        let encoded = EncodedValue::encode(value)?;
        if !matches!(self.file_type, ValueType::Enum(_)) {
            return Ok(encoded);
        }
        match encoded.as_bytes() {
            &[index] => self
                .to_file
                .get(usize::from(index))
                .map(|&index| EncodedValue::from_bytes(&[index]))
                .ok_or(StorageError::Incompatible),
            _ => Err(StorageError::Incompatible),
        }
    }

    pub(crate) fn decode<V: DiskValue>(&self, value: &EncodedValue) -> Result<V, StorageError> {
        if !matches!(self.file_type, ValueType::Enum(_)) {
            return V::decode(value.as_bytes());
        }
        match value.as_bytes() {
            &[index] => {
                let index = self.to_type.get(usize::from(index));
                V::decode(&[*index.ok_or(StorageError::Corrupt)?])
            }
            _ => Err(StorageError::Corrupt),
        }
    }
}

impl Node {
    pub(super) fn decode_value(bytes: &[u8]) -> Result<Self, StorageError> {
        if bytes.len() > EncodedValue::MAX_LEN {
            return Err(StorageError::Corrupt);
        }
        Ok(Node::Value(EncodedValue::from_bytes(bytes)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::format::NodeKind;
    use alloc::{string::ToString, vec};

    fn enum_type(names: &[&str]) -> ValueType {
        ValueType::Enum(names.iter().map(|name| name.to_string()).collect())
    }

    /// 並びが同じ列挙型は番号をそのまま使い、一覧の数以上の番号は読み書きしない。
    #[test]
    fn codec_keeps_index_and_rejects_out_of_range() {
        let low_high = enum_type(&["low", "high"]);
        let codec = ValueCodec::new(low_high.clone(), Some(&low_high)).unwrap();
        assert_eq!(codec.file_type(), &low_high);
        assert_eq!(codec.encode(&1u8).unwrap().as_bytes(), [1]);
        assert_eq!(codec.decode::<u8>(&EncodedValue::from_bytes(&[1])), Ok(1));
        assert_eq!(codec.encode(&2u8), Err(StorageError::Incompatible));
        assert_eq!(
            codec.decode::<u8>(&EncodedValue::from_bytes(&[2])),
            Err(StorageError::Corrupt)
        );
    }

    /// 並びが違う列挙型は名前で番号を読み替え、型にだけある名前はファイルの一覧の末尾に足す。
    #[test]
    fn codec_maps_variants_by_name() {
        let codec = ValueCodec::new(
            enum_type(&["low", "high"]),
            Some(&enum_type(&["medium", "high", "low"])),
        )
        .unwrap();
        assert_eq!(codec.file_type(), &enum_type(&["low", "high", "medium"]));
        assert_eq!(codec.variants(), ["low", "high", "medium"]);
        // 型の 0 番 medium はファイルの 2 番、ファイルの 0 番 low は型の 2 番
        assert_eq!(codec.encode(&0u8).unwrap().as_bytes(), [2]);
        assert_eq!(codec.decode::<u8>(&EncodedValue::from_bytes(&[0])), Ok(2));
    }

    /// ファイルにあって型にない名前があるか、列挙型でない値の型が違えば開けない。
    #[test]
    fn codec_rejects_mismatch() {
        let file = enum_type(&["low", "high"]);
        let expected = enum_type(&["low"]);
        assert_eq!(
            ValueCodec::new(file.clone(), Some(&expected)).err(),
            Some(StorageError::ValueTypeMismatch {
                expected,
                found: file
            })
        );
        assert_eq!(
            ValueCodec::new(ValueType::Uint8, Some(&ValueType::Uint16)).err(),
            Some(StorageError::ValueTypeMismatch {
                expected: ValueType::Uint16,
                found: ValueType::Uint8
            })
        );
    }

    /// 型を渡さなければ、列挙型のファイルをその一覧のまま開き、列挙型でないファイルは開かない。
    #[test]
    fn codec_without_expected_uses_file_variants() {
        let file = enum_type(&["low", "high"]);
        let codec = ValueCodec::new(file.clone(), None).unwrap();
        assert_eq!(codec.file_type(), &file);
        assert_eq!(codec.encode(&1u8).unwrap().as_bytes(), [1]);
        assert_eq!(
            ValueCodec::new(ValueType::Uint8, None).err(),
            Some(StorageError::ValueTypeMismatch {
                expected: ValueType::Enum(vec![]),
                found: ValueType::Uint8
            })
        );
    }

    /// ファイルに記録できない型では開かない。
    #[test]
    fn codec_rejects_unrecordable_expected() {
        let file = enum_type(&["low"]);
        assert_eq!(
            ValueCodec::new(file, Some(&enum_type(&["low", "low"]))).err(),
            Some(StorageError::Incompatible)
        );
    }

    #[test]
    fn encode_rejects_value_longer_than_max_len() {
        assert!(EncodedValue::encode(&"a".repeat(EncodedValue::MAX_LEN)).is_ok());
        assert_eq!(
            EncodedValue::encode(&"a".repeat(EncodedValue::MAX_LEN + 1)),
            Err(StorageError::ValueTooLarge)
        );
    }

    #[test]
    fn decode_rejects_value_longer_than_max_len() {
        let bytes = [7u8; EncodedValue::MAX_LEN + 1];
        assert!(Node::decode(NodeKind::Value, &bytes[..EncodedValue::MAX_LEN]).is_ok());
        assert_eq!(
            Node::decode(NodeKind::Value, &bytes),
            Err(StorageError::Corrupt)
        );
    }
}
