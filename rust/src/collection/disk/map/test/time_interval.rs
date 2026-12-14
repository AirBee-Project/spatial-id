use super::TempFile;
use crate::collection::disk::SpatialIdMap as DiskMap;
use crate::collection::mem::SpatialIdMap as MemMap;
use crate::{AllowedIntervals, Interval, RangeId, SingleId};
use futures_util::TryStreamExt;

/// ディスク版も、メモリ版と同じ値で時間方向に結合する。
#[compio::test]
async fn time_interval_matches_mem() {
    let file = TempFile::new();
    let base = SingleId::new(20, 9, 931389, 412900).unwrap();
    let mut disk = DiskMap::<u32>::open(&file.0).await.unwrap();
    let mut mem = MemMap::new();
    for (t, value) in [(491666, 30), (491667, 30), (491668, 80)] {
        let id = base.time_with(Interval::HOUR, t).unwrap();
        disk.insert(id, value).await.unwrap();
        mem.insert(id, value);
    }
    disk.commit().await.unwrap();

    let calendar = AllowedIntervals::calendar();
    let got: Vec<(RangeId, u32)> = disk
        .iter()
        .time_interval(calendar)
        .try_collect()
        .await
        .unwrap();
    let expected: Vec<(RangeId, u32)> = mem
        .iter()
        .time_interval(calendar)
        .map(|(id, v)| (id, *v))
        .collect();
    assert_eq!(got, expected);
    assert_eq!(
        got.iter()
            .map(|(id, v)| (id.to_string(), *v))
            .collect::<Vec<_>>(),
        [
            ("20/9/931389/412900_3600/491666:491667".to_string(), 30),
            ("20/9/931389/412900_3600/491668".to_string(), 80),
        ]
    );
    disk.close().await.unwrap();
}
