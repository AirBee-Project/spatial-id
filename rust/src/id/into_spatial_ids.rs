use crate::collection::mem::core::{FlexTreeCore, IntoIter as CoreIntoIter};
use crate::{FlexId, RangeId, SingleId, SpatialId};
use alloc::vec::Vec;
use core::iter;
use core::ops::RangeFull;

mod private {
    use crate::{FlexId, RangeId, SingleId, SpatialId};
    use alloc::vec::Vec;
    use core::ops::RangeFull;

    pub trait Sealed {}

    impl Sealed for SingleId {}
    impl Sealed for RangeId {}
    impl Sealed for FlexId {}
    impl<T: SpatialId> Sealed for &T {}
    impl<T: SpatialId, const N: usize> Sealed for [T; N] {}
    impl<T: SpatialId, const N: usize> Sealed for &[T; N] {}
    impl<T: SpatialId> Sealed for &[T] {}
    impl<T: SpatialId> Sealed for Vec<T> {}
    impl<T: SpatialId> Sealed for &Vec<T> {}
    impl Sealed for RangeFull {}
}

/// 1つまたは複数の空間IDを受け取るメソッドに渡せる型。
///
/// [`SingleId`]・[`RangeId`]・[`FlexId`] の単体や参照、配列・スライス・[`Vec`]、
/// および全空間を表す `..`（[`RangeFull`]）を渡せる。
///
/// # 動作例
///
/// 単一の空間ID・複数の空間ID・全空間（`..`）を同じメソッドへ渡す:
/// ```
/// use spatial_id::collection::mem::SpatialIdMap;
/// use spatial_id::SingleId;
///
/// let a = SingleId::new(20, 0, 100, 0).unwrap();
/// let b = SingleId::new(20, 0, 102, 0).unwrap();
///
/// let mut map = SpatialIdMap::new();
/// map.insert(a, 1_u32);
/// map.insert([a, b], 2);
///
/// assert_eq!(map.get(&[a, b]).count(), 2);
/// assert_eq!(map.get(..).count(), 2);
/// ```
pub trait IntoSpatialIds: private::Sealed {
    #[doc(hidden)]
    fn into_range_ids(self) -> impl Iterator<Item = RangeId>;

    #[doc(hidden)]
    fn into_flex_ids(self) -> impl Iterator<Item = FlexId>;

    #[doc(hidden)]
    fn into_disjoint_flex_ids(self) -> impl Iterator<Item = FlexId> + 'static;
}

macro_rules! impl_for_spatial_id {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl IntoSpatialIds for $ty {
                fn into_range_ids(self) -> impl Iterator<Item = RangeId> {
                    iter::once(self.into())
                }

                fn into_flex_ids(self) -> impl Iterator<Item = FlexId> {
                    SpatialId::flex_ids(self)
                }

                fn into_disjoint_flex_ids(self) -> impl Iterator<Item = FlexId> + 'static {
                    SpatialId::flex_ids(self)
                }
            }
        )+
    };
}

impl_for_spatial_id!(SingleId, RangeId, FlexId);

impl<T: SpatialId> IntoSpatialIds for &T {
    fn into_range_ids(self) -> impl Iterator<Item = RangeId> {
        iter::once((*self).into())
    }

    fn into_flex_ids(self) -> impl Iterator<Item = FlexId> {
        (*self).flex_ids()
    }

    fn into_disjoint_flex_ids(self) -> impl Iterator<Item = FlexId> + 'static {
        (*self).flex_ids()
    }
}

impl<T: SpatialId, const N: usize> IntoSpatialIds for [T; N] {
    fn into_range_ids(self) -> impl Iterator<Item = RangeId> {
        self.into_iter().map(Into::into)
    }

    fn into_flex_ids(self) -> impl Iterator<Item = FlexId> {
        self.into_iter().flat_map(SpatialId::flex_ids)
    }

    fn into_disjoint_flex_ids(self) -> impl Iterator<Item = FlexId> + 'static {
        disjoint_flex_ids_from_slice(&self)
    }
}

impl<T: SpatialId, const N: usize> IntoSpatialIds for &[T; N] {
    fn into_range_ids(self) -> impl Iterator<Item = RangeId> {
        self.iter().copied().map(Into::into)
    }

    fn into_flex_ids(self) -> impl Iterator<Item = FlexId> {
        self.iter().copied().flat_map(SpatialId::flex_ids)
    }

    fn into_disjoint_flex_ids(self) -> impl Iterator<Item = FlexId> + 'static {
        disjoint_flex_ids_from_slice(self.as_slice())
    }
}

impl<T: SpatialId> IntoSpatialIds for &[T] {
    fn into_range_ids(self) -> impl Iterator<Item = RangeId> {
        self.iter().copied().map(Into::into)
    }

    fn into_flex_ids(self) -> impl Iterator<Item = FlexId> {
        self.iter().copied().flat_map(SpatialId::flex_ids)
    }

    fn into_disjoint_flex_ids(self) -> impl Iterator<Item = FlexId> + 'static {
        disjoint_flex_ids_from_slice(self)
    }
}

impl<T: SpatialId> IntoSpatialIds for Vec<T> {
    fn into_range_ids(self) -> impl Iterator<Item = RangeId> {
        self.into_iter().map(Into::into)
    }

    fn into_flex_ids(self) -> impl Iterator<Item = FlexId> {
        self.into_iter().flat_map(SpatialId::flex_ids)
    }

    fn into_disjoint_flex_ids(self) -> impl Iterator<Item = FlexId> + 'static {
        disjoint_flex_ids_from_slice(&self)
    }
}

impl<T: SpatialId> IntoSpatialIds for &Vec<T> {
    fn into_range_ids(self) -> impl Iterator<Item = RangeId> {
        self.iter().copied().map(Into::into)
    }

    fn into_flex_ids(self) -> impl Iterator<Item = FlexId> {
        self.iter().copied().flat_map(SpatialId::flex_ids)
    }

    fn into_disjoint_flex_ids(self) -> impl Iterator<Item = FlexId> + 'static {
        disjoint_flex_ids_from_slice(self.as_slice())
    }
}

impl IntoSpatialIds for RangeFull {
    fn into_range_ids(self) -> impl Iterator<Item = RangeId> {
        iter::once(RangeId::WHOLE)
    }

    fn into_flex_ids(self) -> impl Iterator<Item = FlexId> {
        FlexId::ROOTS.into_iter()
    }

    fn into_disjoint_flex_ids(self) -> impl Iterator<Item = FlexId> + 'static {
        FlexId::ROOTS.into_iter()
    }
}

/// 0件・1件ではヒープ確保せず、2件以上のときだけ和集合化して互いに素な [`FlexId`] 列を返す。
fn disjoint_flex_ids_from_slice<T: SpatialId>(ids: &[T]) -> impl Iterator<Item = FlexId> + use<T> {
    enum Iter<I> {
        Empty,
        Single(I),
        Normalized(CoreIntoIter<()>),
    }

    impl<I: Iterator<Item = FlexId>> Iterator for Iter<I> {
        type Item = FlexId;

        fn next(&mut self) -> Option<FlexId> {
            match self {
                Self::Empty => None,
                Self::Single(iter) => iter.next(),
                Self::Normalized(iter) => iter.next().map(|(id, ())| id),
            }
        }
    }

    match ids {
        [] => Iter::Empty,
        [only] => Iter::Single(only.flex_ids()),
        many => {
            let mut set = FlexTreeCore::default();
            for &id in many {
                set.insert(id.flex_ids(), ());
            }
            Iter::Normalized(set.into_iter())
        }
    }
}
