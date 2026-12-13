use crate::collection::ValueType;
use alloc::string::{String, ToString};
use core::cmp::Ordering;

/// 式評価器が扱うスカラー値。[`DiskValue`](crate::collection::DiskValue) と 1 対 1 で対応する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprValue {
    Empty,
    Bool(bool),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    String(String),
    Enum(u8),
}

impl ExprValue {
    /// この値の基本型が `ty` と一致するかを返す（`Enum` は範囲チェックのみ）。
    pub(crate) fn matches_type(&self, ty: &ValueType) -> bool {
        match (self, ty) {
            (Self::Empty, ValueType::Empty)
            | (Self::Bool(_), ValueType::Boolean)
            | (Self::U8(_), ValueType::Uint8)
            | (Self::U16(_), ValueType::Uint16)
            | (Self::U32(_), ValueType::Uint32)
            | (Self::U64(_), ValueType::Uint64)
            | (Self::I8(_), ValueType::Int8)
            | (Self::I16(_), ValueType::Int16)
            | (Self::I32(_), ValueType::Int32)
            | (Self::I64(_), ValueType::Int64)
            | (Self::String(_), ValueType::String) => true,
            (Self::Enum(idx), ValueType::Enum(variants)) => usize::from(*idx) < variants.len(),
            _ => false,
        }
    }

    pub(crate) fn as_bool(&self) -> bool {
        match self {
            Self::Bool(b) => *b,
            _ => unreachable!("型チェック済みの bool 以外が渡された"),
        }
    }

    /// 整数リテラル値（`i128`）を、指定された整数 [`ValueType`] の範囲内なら変換する。
    pub fn from_int_literal(n: i128, ty: &ValueType) -> Option<Self> {
        match ty {
            ValueType::Uint8 => u8::try_from(n).ok().map(Self::U8),
            ValueType::Uint16 => u16::try_from(n).ok().map(Self::U16),
            ValueType::Uint32 => u32::try_from(n).ok().map(Self::U32),
            ValueType::Uint64 => u64::try_from(n).ok().map(Self::U64),
            ValueType::Int8 => i8::try_from(n).ok().map(Self::I8),
            ValueType::Int16 => i16::try_from(n).ok().map(Self::I16),
            ValueType::Int32 => i32::try_from(n).ok().map(Self::I32),
            ValueType::Int64 => i64::try_from(n).ok().map(Self::I64),
            _ => None,
        }
    }

    /// 飽和キャストで整数型へ変換する。
    pub(crate) fn saturating_from_i128(n: i128, ty: &ValueType) -> Self {
        match ty {
            ValueType::Uint8 => Self::U8(n.clamp(i128::from(u8::MIN), i128::from(u8::MAX)) as u8),
            ValueType::Uint16 => {
                Self::U16(n.clamp(i128::from(u16::MIN), i128::from(u16::MAX)) as u16)
            }
            ValueType::Uint32 => {
                Self::U32(n.clamp(i128::from(u32::MIN), i128::from(u32::MAX)) as u32)
            }
            ValueType::Uint64 => {
                Self::U64(n.clamp(i128::from(u64::MIN), i128::from(u64::MAX)) as u64)
            }
            ValueType::Int8 => Self::I8(n.clamp(i128::from(i8::MIN), i128::from(i8::MAX)) as i8),
            ValueType::Int16 => {
                Self::I16(n.clamp(i128::from(i16::MIN), i128::from(i16::MAX)) as i16)
            }
            ValueType::Int32 => {
                Self::I32(n.clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i32)
            }
            ValueType::Int64 => {
                Self::I64(n.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64)
            }
            _ => unreachable!("整数型以外への飽和キャスト"),
        }
    }

    pub fn as_i128(&self) -> Option<i128> {
        match self {
            Self::U8(v) => Some(i128::from(*v)),
            Self::U16(v) => Some(i128::from(*v)),
            Self::U32(v) => Some(i128::from(*v)),
            Self::U64(v) => Some(i128::from(*v)),
            Self::I8(v) => Some(i128::from(*v)),
            Self::I16(v) => Some(i128::from(*v)),
            Self::I32(v) => Some(i128::from(*v)),
            Self::I64(v) => Some(i128::from(*v)),
            _ => None,
        }
    }

    pub(crate) fn cmp_same_type(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Bool(a), Self::Bool(b)) => a.cmp(b),
            (Self::U8(a), Self::U8(b)) => a.cmp(b),
            (Self::U16(a), Self::U16(b)) => a.cmp(b),
            (Self::U32(a), Self::U32(b)) => a.cmp(b),
            (Self::U64(a), Self::U64(b)) => a.cmp(b),
            (Self::I8(a), Self::I8(b)) => a.cmp(b),
            (Self::I16(a), Self::I16(b)) => a.cmp(b),
            (Self::I32(a), Self::I32(b)) => a.cmp(b),
            (Self::I64(a), Self::I64(b)) => a.cmp(b),
            (Self::String(a), Self::String(b)) => a.cmp(b),
            (Self::Enum(a), Self::Enum(b)) => a.cmp(b),
            _ => unreachable!("型チェック済みの異なる型同士の比較"),
        }
    }

    pub(crate) fn saturating_neg(&self) -> Self {
        match self {
            Self::I8(v) => Self::I8(v.saturating_neg()),
            Self::I16(v) => Self::I16(v.saturating_neg()),
            Self::I32(v) => Self::I32(v.saturating_neg()),
            Self::I64(v) => Self::I64(v.saturating_neg()),
            _ => unreachable!("符号付き整数以外の単項マイナス"),
        }
    }

    pub(crate) fn saturating_abs(&self) -> Self {
        match self {
            Self::U8(v) => Self::U8(*v),
            Self::U16(v) => Self::U16(*v),
            Self::U32(v) => Self::U32(*v),
            Self::U64(v) => Self::U64(*v),
            Self::I8(v) => Self::I8(v.saturating_abs()),
            Self::I16(v) => Self::I16(v.saturating_abs()),
            Self::I32(v) => Self::I32(v.saturating_abs()),
            Self::I64(v) => Self::I64(v.saturating_abs()),
            _ => unreachable!("整数以外の ABS"),
        }
    }

    pub(crate) fn saturating_add(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::U8(a), Self::U8(b)) => Self::U8(a.saturating_add(*b)),
            (Self::U16(a), Self::U16(b)) => Self::U16(a.saturating_add(*b)),
            (Self::U32(a), Self::U32(b)) => Self::U32(a.saturating_add(*b)),
            (Self::U64(a), Self::U64(b)) => Self::U64(a.saturating_add(*b)),
            (Self::I8(a), Self::I8(b)) => Self::I8(a.saturating_add(*b)),
            (Self::I16(a), Self::I16(b)) => Self::I16(a.saturating_add(*b)),
            (Self::I32(a), Self::I32(b)) => Self::I32(a.saturating_add(*b)),
            (Self::I64(a), Self::I64(b)) => Self::I64(a.saturating_add(*b)),
            _ => unreachable!("型チェック済みの加算以外"),
        }
    }

    pub(crate) fn saturating_sub(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::U8(a), Self::U8(b)) => Self::U8(a.saturating_sub(*b)),
            (Self::U16(a), Self::U16(b)) => Self::U16(a.saturating_sub(*b)),
            (Self::U32(a), Self::U32(b)) => Self::U32(a.saturating_sub(*b)),
            (Self::U64(a), Self::U64(b)) => Self::U64(a.saturating_sub(*b)),
            (Self::I8(a), Self::I8(b)) => Self::I8(a.saturating_sub(*b)),
            (Self::I16(a), Self::I16(b)) => Self::I16(a.saturating_sub(*b)),
            (Self::I32(a), Self::I32(b)) => Self::I32(a.saturating_sub(*b)),
            (Self::I64(a), Self::I64(b)) => Self::I64(a.saturating_sub(*b)),
            _ => unreachable!("型チェック済みの減算以外"),
        }
    }

    pub(crate) fn saturating_mul(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::U8(a), Self::U8(b)) => Self::U8(a.saturating_mul(*b)),
            (Self::U16(a), Self::U16(b)) => Self::U16(a.saturating_mul(*b)),
            (Self::U32(a), Self::U32(b)) => Self::U32(a.saturating_mul(*b)),
            (Self::U64(a), Self::U64(b)) => Self::U64(a.saturating_mul(*b)),
            (Self::I8(a), Self::I8(b)) => Self::I8(a.saturating_mul(*b)),
            (Self::I16(a), Self::I16(b)) => Self::I16(a.saturating_mul(*b)),
            (Self::I32(a), Self::I32(b)) => Self::I32(a.saturating_mul(*b)),
            (Self::I64(a), Self::I64(b)) => Self::I64(a.saturating_mul(*b)),
            _ => unreachable!("型チェック済みの乗算以外"),
        }
    }

    /// ゼロ除算ではエラーを出さず 0 を返し、オーバーフロー時は飽和する。
    pub(crate) fn saturating_div(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::U8(a), Self::U8(b)) => Self::U8(if *b == 0 { 0 } else { a / b }),
            (Self::U16(a), Self::U16(b)) => Self::U16(if *b == 0 { 0 } else { a / b }),
            (Self::U32(a), Self::U32(b)) => Self::U32(if *b == 0 { 0 } else { a / b }),
            (Self::U64(a), Self::U64(b)) => Self::U64(if *b == 0 { 0 } else { a / b }),
            (Self::I8(a), Self::I8(b)) => Self::I8(if *b == 0 { 0 } else { a.saturating_div(*b) }),
            (Self::I16(a), Self::I16(b)) => {
                Self::I16(if *b == 0 { 0 } else { a.saturating_div(*b) })
            }
            (Self::I32(a), Self::I32(b)) => {
                Self::I32(if *b == 0 { 0 } else { a.saturating_div(*b) })
            }
            (Self::I64(a), Self::I64(b)) => {
                Self::I64(if *b == 0 { 0 } else { a.saturating_div(*b) })
            }
            _ => unreachable!("型チェック済みの除算以外"),
        }
    }

    /// ゼロ除算ではエラーを出さず 0 を返す。
    pub(crate) fn safe_rem(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::U8(a), Self::U8(b)) => Self::U8(if *b == 0 { 0 } else { a % b }),
            (Self::U16(a), Self::U16(b)) => Self::U16(if *b == 0 { 0 } else { a % b }),
            (Self::U32(a), Self::U32(b)) => Self::U32(if *b == 0 { 0 } else { a % b }),
            (Self::U64(a), Self::U64(b)) => Self::U64(if *b == 0 { 0 } else { a % b }),
            (Self::I8(a), Self::I8(b)) => Self::I8(if *b == 0 { 0 } else { a.wrapping_rem(*b) }),
            (Self::I16(a), Self::I16(b)) => Self::I16(if *b == 0 { 0 } else { a.wrapping_rem(*b) }),
            (Self::I32(a), Self::I32(b)) => Self::I32(if *b == 0 { 0 } else { a.wrapping_rem(*b) }),
            (Self::I64(a), Self::I64(b)) => Self::I64(if *b == 0 { 0 } else { a.wrapping_rem(*b) }),
            _ => unreachable!("型チェック済みの剰余以外"),
        }
    }

    pub(crate) fn cast_to(&self, target: &ValueType, source_ty: &ValueType) -> Self {
        if matches!(target, ValueType::String) {
            return Self::String(self.to_display_string(source_ty));
        }
        if matches!(target, ValueType::Boolean) {
            return match self {
                Self::Bool(b) => Self::Bool(*b),
                other => Self::Bool(other.as_i128().is_some_and(|n| n != 0)),
            };
        }
        if let Self::Bool(b) = self {
            return Self::saturating_from_i128(i128::from(*b), target);
        }
        if let Some(n) = self.as_i128() {
            return Self::saturating_from_i128(n, target);
        }
        if matches!(
            (self, target),
            (Self::String(_), ValueType::String) | (Self::Enum(_), ValueType::Enum(_))
        ) {
            return self.clone();
        }
        unreachable!("コンパイル時に検証された CAST のみ到達する")
    }

    pub(crate) fn to_display_string(&self, ty: &ValueType) -> String {
        match (self, ty) {
            (Self::Empty, _) => String::new(),
            (Self::Bool(b), _) => if *b { "true" } else { "false" }.to_string(),
            (Self::U8(v), _) => v.to_string(),
            (Self::U16(v), _) => v.to_string(),
            (Self::U32(v), _) => v.to_string(),
            (Self::U64(v), _) => v.to_string(),
            (Self::I8(v), _) => v.to_string(),
            (Self::I16(v), _) => v.to_string(),
            (Self::I32(v), _) => v.to_string(),
            (Self::I64(v), _) => v.to_string(),
            (Self::String(s), _) => s.clone(),
            (Self::Enum(idx), ValueType::Enum(variants)) => {
                variants.get(usize::from(*idx)).cloned().unwrap_or_default()
            }
            (Self::Enum(idx), _) => idx.to_string(),
        }
    }
}
