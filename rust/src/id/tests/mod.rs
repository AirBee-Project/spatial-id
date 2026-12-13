pub mod overflow;
mod zorder;

mod flex_ids {
    use alloc::vec::Vec;

    use crate::{FlexId, RangeId, SingleId, SpatialIdSet};

    /// `flex_ids` が返す `FlexId` を全部足すと、元の空間IDの領域をちょうど覆う。
    #[test]
    fn flex_ids_cover_the_original_region() {
        let single = SingleId::new(5, 3, 2, 10).unwrap();
        let range = RangeId::new(4, [-3, 6], [8, 9], [5, 10]).unwrap();
        let flex = FlexId::new(4, 1, 4, 3, 4, 2).unwrap();

        assert_eq!(flex.flex_ids().collect::<Vec<_>>(), [flex]);
        assert_eq!(
            single.flex_ids().collect::<SpatialIdSet>(),
            SpatialIdSet::from_iter([single])
        );
        assert_eq!(
            range.flex_ids().collect::<SpatialIdSet>(),
            SpatialIdSet::from_iter([range])
        );
    }
}

mod try_from {
    use crate::{Error, FlexId, Interval, RangeId, SingleId, SpatialIdError};

    #[test]
    fn range_to_single() {
        let single = SingleId::new(5, 3, 2, 10)
            .unwrap()
            .time_with(Interval::HOUR, 4)
            .unwrap();
        let unit_range = RangeId::from(single);
        assert_eq!(SingleId::try_from(&unit_range), Ok(single));
        assert_eq!(SingleId::try_from(unit_range), Ok(single));

        let multi_spatial = RangeId::new(5, [3, 4], [2, 2], [10, 10]).unwrap();
        assert_eq!(
            SingleId::try_from(multi_spatial),
            Err(Error::SpatialId(SpatialIdError::NotSingle {
                target: "SingleId",
            }))
        );

        let multi_time = RangeId::new(5, [3, 3], [2, 2], [10, 10])
            .unwrap()
            .time_with(Interval::HOUR, [0, 1])
            .unwrap();
        assert_eq!(
            SingleId::try_from(multi_time),
            Err(Error::SpatialId(SpatialIdError::NotSingle {
                target: "SingleId",
            }))
        );
    }

    #[test]
    fn flex_to_single() {
        let uniform = FlexId::new(4, 1, 4, 3, 4, 2).unwrap();
        let expected = SingleId::new(4, 1, 3, 2).unwrap();
        assert_eq!(SingleId::try_from(&uniform), Ok(expected));
        assert_eq!(SingleId::try_from(uniform), Ok(expected));

        let mixed = FlexId::new(4, 1, 5, 3, 4, 2).unwrap();
        assert_eq!(
            SingleId::try_from(mixed),
            Err(Error::SpatialId(SpatialIdError::NotSingle {
                target: "SingleId",
            }))
        );
    }

    #[test]
    fn single_to_flex() {
        let no_time = SingleId::new(5, 3, 2, 10).unwrap();
        let expected = FlexId::new(5, 3, 5, 2, 5, 10).unwrap();
        assert_eq!(FlexId::try_from(&no_time), Ok(expected));
        assert_eq!(FlexId::try_from(no_time), Ok(expected));

        let pow2_time = no_time.time_with(Interval::new(1024).unwrap(), 3).unwrap();
        assert!(FlexId::try_from(pow2_time).is_ok());

        // 3600 秒は 2 の冪乗ではないため複数の TimeSegment に分かれる
        let hour_time = no_time.time_with(Interval::HOUR, 0).unwrap();
        assert_eq!(
            FlexId::try_from(hour_time),
            Err(Error::SpatialId(SpatialIdError::NotSingle {
                target: "FlexId",
            }))
        );
    }

    #[test]
    fn range_to_flex() {
        let aligned = RangeId::new(4, [0, 1], [2, 3], [4, 7]).unwrap();
        let expected = FlexId::new(3, 0, 3, 1, 2, 1).unwrap();
        assert_eq!(FlexId::try_from(&aligned), Ok(expected));
        assert_eq!(FlexId::try_from(aligned), Ok(expected));

        let unaligned = RangeId::new(4, [1, 2], [2, 3], [4, 7]).unwrap();
        assert_eq!(
            FlexId::try_from(unaligned),
            Err(Error::SpatialId(SpatialIdError::NotSingle {
                target: "FlexId",
            }))
        );
    }
}
