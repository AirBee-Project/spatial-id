use super::{TempFile, entries, mem_entries};
use crate::collection::{DiskValue, ValueType};
use crate::collection::{disk::SpatialIdMap as DiskMap, mem::SpatialIdMap as MemMap};
use crate::{Error, SingleId, StorageError};

/// 開いているファイルは、ほかのハンドルから開けない。
#[compio::test]
async fn rejects_locked_file() {
    let file = TempFile::new();
    let map = DiskMap::<u8>::open(&file.0).await.unwrap();
    assert!(matches!(
        DiskMap::<u8>::open(&file.0).await,
        Err(Error::Storage(StorageError::Locked))
    ));
    map.close().await.unwrap();
}

/// abort は最後のコミット以降の変更を捨て、そのあとの変更とコミットは続けられる。
#[compio::test]
async fn abort_discards_changes_after_last_commit() {
    let file = TempFile::new();
    let a = SingleId::new(10, 0, 1, 2).unwrap();
    let b = SingleId::new(10, -1, 3, 4).unwrap();
    let mut disk = DiskMap::<u32>::open(&file.0).await.unwrap();
    let mut committed = MemMap::<u32>::new();
    disk.insert(a, 1).await.unwrap();
    disk.abort();
    assert!(disk.is_empty());

    disk.insert(a, 1).await.unwrap();
    committed.insert(a, 1);
    disk.commit().await.unwrap();

    disk.insert(a, 2).await.unwrap();
    disk.insert(b, 3).await.unwrap();
    disk.clear();
    disk.abort();
    assert_eq!(entries(&disk), mem_entries(&committed));

    disk.insert(b, 3).await.unwrap();
    committed.insert(b, 3);
    disk.commit().await.unwrap();
    disk.close().await.unwrap();

    let reopened = DiskMap::<u32>::open(&file.0).await.unwrap();
    assert_eq!(entries(&reopened), mem_entries(&committed));
    reopened.close().await.unwrap();
}

/// stats は読み書きの回数を数え、file_size は compact するまで参照されなくなったページも含める。
#[compio::test]
async fn stats_count_io_and_file_size_until_compact() {
    let file = TempFile::new();
    let mut disk = DiskMap::<u32>::open(&file.0).await.unwrap();
    let opened = disk.stats();
    // commit ごとにルートを書き直すので、前のルートは参照されなくなる
    for x in 0..20 {
        disk.insert(SingleId::new(10, 0, x, 0).unwrap(), x)
            .await
            .unwrap();
        disk.commit().await.unwrap();
    }
    let inserted = disk.stats();
    assert!(inserted.page_reads + inserted.cache_hits > opened.page_reads + opened.cache_hits);
    assert!(inserted.page_writes > opened.page_writes);
    assert!(inserted.syncs > opened.syncs);
    assert!(inserted.round_trips > opened.round_trips);

    let before_compact = disk.file_size();
    disk.compact().await.unwrap();
    let compacted = disk.file_size();
    assert!(compacted < before_compact);
    disk.close().await.unwrap();
    assert_eq!(std::fs::metadata(&file.0).unwrap().len(), compacted);
}

/// 別の値の型で作ったファイルは ValueTypeMismatch で開けない。
#[compio::test]
async fn rejects_file_of_other_value_type() {
    let file = TempFile::new();
    let mut disk = DiskMap::<String>::open(&file.0).await.unwrap();
    disk.insert(SingleId::new(12, 0, 10, 20).unwrap(), "alpha".into())
        .await
        .unwrap();
    disk.commit().await.unwrap();
    disk.close().await.unwrap();

    assert!(matches!(
        DiskMap::<u64>::open(&file.0).await,
        Err(Error::Storage(StorageError::ValueTypeMismatch {
            expected: ValueType::Uint64,
            found: ValueType::String,
        }))
    ));
}

#[derive(Debug, Clone, PartialEq, DiskValue)]
#[disk_value(rename_all = "lowercase")]
enum Risk {
    Low,
    High,
}

/// バリアントの並びが違う列挙型。
#[derive(Debug, Clone, PartialEq, DiskValue)]
#[disk_value(rename_all = "lowercase")]
enum ReorderedRisk {
    High,
    Low,
}

/// [`Risk`] にバリアントを足した列挙型。
#[derive(Debug, Clone, PartialEq, DiskValue)]
#[disk_value(rename_all = "lowercase")]
enum ExtendedRisk {
    Medium,
    High,
    Low,
}

/// 列挙型の値はバリアントの名前で読み書きするので、並びが違う型やバリアントを足した型でも開ける。
/// ファイルの一覧は作ったときから変わらないので、足したバリアントは書けない。
/// ファイルにあるバリアントを持たない型では開けない。
#[compio::test]
async fn enum_matches_variants_by_name() {
    let file = TempFile::new();
    let a = SingleId::new(12, 0, 10, 20).unwrap();
    let b = SingleId::new(12, 0, 11, 20).unwrap();
    let mut disk = DiskMap::<Risk>::open(&file.0).await.unwrap();
    disk.insert(a, Risk::High).await.unwrap();
    disk.insert(b, Risk::Low).await.unwrap();
    disk.commit().await.unwrap();
    disk.close().await.unwrap();

    let disk = DiskMap::<ReorderedRisk>::open(&file.0).await.unwrap();
    let mut expected = MemMap::<ReorderedRisk>::new();
    expected.insert(a, ReorderedRisk::High);
    expected.insert(b, ReorderedRisk::Low);
    assert_eq!(entries(&disk), mem_entries(&expected));
    disk.close().await.unwrap();

    let mut disk = DiskMap::<ExtendedRisk>::open(&file.0).await.unwrap();
    assert_eq!(disk.variants(), ["low", "high"]);
    assert!(matches!(
        disk.insert(a, ExtendedRisk::Medium).await,
        Err(Error::Storage(StorageError::Incompatible))
    ));
    disk.insert(b, ExtendedRisk::High).await.unwrap();
    disk.commit().await.unwrap();
    disk.compact().await.unwrap();
    disk.close().await.unwrap();

    let disk = DiskMap::<Risk>::open(&file.0).await.unwrap();
    let mut expected = MemMap::<Risk>::new();
    expected.insert(a, Risk::High);
    expected.insert(b, Risk::High);
    assert_eq!(entries(&disk), mem_entries(&expected));
    disk.close().await.unwrap();

    let extended = TempFile::new();
    let mut disk = DiskMap::<ExtendedRisk>::open(&extended.0).await.unwrap();
    disk.commit().await.unwrap();
    disk.close().await.unwrap();
    assert!(matches!(
        DiskMap::<Risk>::open(&extended.0).await,
        Err(Error::Storage(StorageError::ValueTypeMismatch {
            expected: ValueType::Enum(e),
            found: ValueType::Enum(f),
        })) if e == ["low", "high"] && f == ["medium", "high", "low"]
    ));
}

/// 辿る範囲のページを階層ごとにまとめて読むので、往復はページの数より十分少ない。
#[compio::test]
async fn reads_pages_in_few_round_trips() {
    let file = TempFile::new();
    let mut disk = DiskMap::<u32>::open(&file.0).await.unwrap();
    for x in 0..100 {
        for y in 0..100 {
            disk.insert(SingleId::new(10, 0, x, y).unwrap(), x * 100 + y)
                .await
                .unwrap();
        }
    }
    disk.commit().await.unwrap();
    disk.close().await.unwrap();

    let disk = DiskMap::<u32>::open(&file.0).await.unwrap();
    let before = disk.stats();
    assert_eq!(disk.count().await.unwrap(), 10_000);
    let after = disk.stats();
    let page_reads = after.page_reads - before.page_reads;
    let round_trips = after.round_trips - before.round_trips;
    assert!(
        round_trips * 4 < page_reads,
        "{round_trips} 回で {page_reads} ページ"
    );
}

/// open_enum はファイルに記録された一覧のまま開き、variants で番号の名前を引ける。
#[compio::test]
async fn open_enum_reads_file_variants() {
    let file = TempFile::new();
    let a = SingleId::new(12, 0, 10, 20).unwrap();
    let b = SingleId::new(12, 0, 11, 20).unwrap();
    let mut disk = DiskMap::<Risk>::open(&file.0).await.unwrap();
    disk.insert(a, Risk::High).await.unwrap();
    disk.commit().await.unwrap();
    disk.close().await.unwrap();

    let mut disk = DiskMap::<u8>::open_enum(&file.0).await.unwrap();
    assert_eq!(disk.variants(), ["low", "high"]);
    let (_, index) = disk.get(a).await.unwrap().next().unwrap();
    assert_eq!(disk.variants()[usize::from(index)], "high");
    assert!(matches!(
        disk.insert(b, 2).await,
        Err(Error::Storage(StorageError::Incompatible))
    ));
    disk.insert(b, 0).await.unwrap();
    disk.commit().await.unwrap();
    disk.close().await.unwrap();

    let disk = DiskMap::<Risk>::open(&file.0).await.unwrap();
    let mut expected = MemMap::<Risk>::new();
    expected.insert(a, Risk::High);
    expected.insert(b, Risk::Low);
    assert_eq!(entries(&disk), mem_entries(&expected));
    disk.close().await.unwrap();
}

/// open_enum は、ファイルがなければ作らずに失敗し、列挙型でないファイルは開かない。
#[compio::test]
async fn open_enum_rejects_missing_or_other_file() {
    let file = TempFile::new();
    let missing = file.0.with_extension("missing");
    assert!(matches!(
        DiskMap::<u8>::open_enum(&missing).await,
        Err(Error::Storage(StorageError::Io {
            kind: std::io::ErrorKind::NotFound,
            ..
        }))
    ));
    assert!(!missing.exists());

    let mut disk = DiskMap::<u8>::open(&file.0).await.unwrap();
    disk.commit().await.unwrap();
    disk.close().await.unwrap();
    assert!(matches!(
        DiskMap::<u8>::open_enum(&file.0).await,
        Err(Error::Storage(StorageError::ValueTypeMismatch {
            found: ValueType::Uint8,
            ..
        }))
    ));
}
