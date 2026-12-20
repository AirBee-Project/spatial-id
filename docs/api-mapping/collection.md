# コレクション（`SpatialIdMap` / `SpatialIdSet` / `SpatialIdIter` / `SpatialIdStream`）言語別メソッド対応表

`SpatialIdMap`・`SpatialIdSet`・`SpatialIdIter`・`SpatialIdStream` の公開メソッドの言語・バックエンド別対応表。新しい言語やバックエンドを追加したときは列を追加する。

`disk` と `http` の値の型は、Rust では `DiskValue` を実装した型（列挙型は `#[derive(DiskValue)]`）、TypeScript では `open` の `valueType` で決める。TypeScript の列挙型は、バリアントの名前の配列か値が文字列の enum で指定する。

`SpatialIdSet` は `mem` にだけある。`disk` と `http` では、空間IDの集合を値を持たない `SpatialIdMap<()>`（TypeScript では値の型 `"empty"`）として扱う。

---

## 1. `SpatialIdMap`

| 働き | Rust (`mem`) | Rust (`disk`) | Rust (`http`) | TypeScript (`mem`) | TypeScript (`http`) |
|---|---|---|---|---|---|
| 新規作成 / 開く | `new()` | `open(path)` | `open(url)`, `open_with_client(client, url)` | `new SpatialIdMap(...)`, `create(...)` | `open(url, valueType)` |
| ファイルに記録された値の型を読む | — | `ValueType::from_disk(path)` | `ValueType::from_http(url)`, `ValueType::from_http_with_client(client, url)` | — | `valueType(url)` |
| `SpatialIdSet` から変換する | `From<SpatialIdSet>`, `From<&SpatialIdSet>` | — | — | `from(set)` | — |
| JSON との相互変換 | `Serialize` / `Deserialize` | — | — | `toJSON()`, `fromJSON(json)` | — |
| 指定領域へ値を挿入する（上書き） | `insert(target, value)` | `insert(target, value)` | — | `insert(id, value)` | — |
| 値がない領域にだけ挿入する（既存優先） | `upsert(target, value)` | `upsert(target, value)` | — | — | — |
| 衝突解決関数を指定して挿入する | `insert_with(...)`, `insert_with_flex_ids(...)` | — | — | — | — |
| 衝突解決関数を指定して別マップを結合する | `merge_with(other, resolve)` | — | — | — | — |
| 重なる部分を切り取って取得する | `get(target)` | `get(target)` | `get(target)` | `get(id)` | `get(id)` |
| 重なる要素を切り取らずに取得する | `get_overlapping(target)` | `get_overlapping(target)` | `get_overlapping(target)` | `getOverlapping(id)` | `getOverlapping(id)` |
| 重なる部分を切り取って削除し返す | `remove(target)` | `remove(target)` | — | `remove(id)` | — |
| 重なる要素を切り取らずに削除し返す | `remove_overlapping(target)` | — | — | `removeOverlapping(id)` | — |
| 面で接する要素を取得する | `spatial_face_neighbors(target)` | — | — | `spatialFaceNeighbors(id)` | — |
| 時間方向に同値の要素を結合して読み出す | `iter().time_interval(allowed)` | `iter().time_interval(allowed)` | `iter().time_interval(allowed)` | `iter().timeInterval(allowed)` | `iter().timeInterval(allowed)` |
| 全要素を走査する | `iter()`, `IntoIterator` | `iter()`（`Stream`） | `iter()`（`Stream`） | `iter()`, `[Symbol.iterator]()` | `iter()`, `[Symbol.asyncIterator]()` |
| 要素数を返す | `count()` | `count()` | `count()` | `count()` | `count()` |
| 空かどうかを判定する | `is_empty()` | `is_empty()` | `is_empty()` | `isEmpty()` | `isEmpty()` |
| 格納されている最大ズームレベルを返す | `max_zoomlevel()` | `max_zoomlevel()` | `max_zoomlevel()` | — | — |
| 格納されている値の最小・最大を返す | `value_range()` | `value_range()` | `value_range()` | — | — |
| 値の範囲・集合でフィルタする | `filter_range(range)`, `filter_values(values)` | — | — | — | — |
| 全要素を削除する | `clear()` | `clear()` | — | `clear()` | — |
| 内部構造を圧縮・最適化する | `compact()` | `compact()` | — | — | — |
| 変更を確定 / 破棄 / クローズする | — | `commit()`, `abort()`, `close()` | — | — | — |
| I/O 統計・ファイルサイズを返す | — | `stats()`, `file_size()` | — | — | — |
| Wasm リソースを解放する | — | — | — | `[Symbol.dispose]()` | `[Symbol.dispose]()` |

---

## 2. `SpatialIdSet`

| 働き | Rust (`mem`) | TypeScript (`mem`) |
|---|---|---|
| 新規作成 / 開く | `new()` | `new SpatialIdSet(...)`, `create(...)` |
| `SpatialIdMap` から変換する | `From<SpatialIdMap<V>>`, `From<&SpatialIdMap<V>>` | `from(map)` |
| JSON との相互変換 | `Serialize` / `Deserialize` | `toJSON()`, `fromJSON(json)` |
| 指定領域を挿入する | `insert(target)` | `insert(id)` |
| 重なる部分を切り取って取得する | `get(target)` | `get(id)` |
| 重なる要素を切り取らずに取得する | `get_overlapping(target)` | `getOverlapping(id)` |
| 重なる部分を切り取って削除し返す | `remove(target)` | `remove(id)` |
| 重なる要素を切り取らずに削除し返す | `remove_overlapping(target)` | `removeOverlapping(id)` |
| 面で接する要素を取得する | `spatial_face_neighbors(target)` | `spatialFaceNeighbors(id)` |
| 時間方向に連続する要素を結合して読み出す | `iter().time_interval(allowed)` | `iter().timeInterval(allowed)` |
| 和集合を作る | `\|` (`BitOr`) | `union(other)` |
| 積集合を作る | `&` (`BitAnd`) | `intersection(other)` |
| 差集合を作る | `-` (`Sub`) | `difference(other)` |
| 全要素を走査する | `iter()`, `IntoIterator` | `iter()`, `[Symbol.iterator]()` |
| 要素数を返す | `count()` | `count()` |
| 空かどうかを判定する | `is_empty()` | `isEmpty()` |
| 格納されている最大ズームレベルを返す | `max_zoomlevel()` | — |
| 全要素を削除する | `clear()` | `clear()` |
| 内部構造を圧縮・最適化する | `compact()` | — |
| Wasm リソースを解放する | — | `[Symbol.dispose]()` |

---

## 3. `SpatialIdIter`

| 働き | Rust | TypeScript |
|---|---|---|
| `RangeId`（既定）として走査する | `Iterator` | `[Symbol.iterator]()` |
| 内部の `FlexId` のまま走査する（結合した列では使えない） | `flex_ids()` | `flexIds()` |
| `SingleId` に展開して走査する | `single_ids()` | `singleIds()` |
| ズームレベルをそろえて `SingleId` に展開して走査する | `single_ids_at_zoom(z)` | `singleIdsAtZoom(z)` |
| 時間方向に結合した列に切り替える（`iter()` が返したものだけ） | `time_interval(allowed)` | `timeInterval(allowed)` |

`time_interval` で結合した列も `SpatialIdIter` で、`flex_ids()` と `time_interval` 以外は同じように使える。

---

## 4. `SpatialIdStream`

`disk` と `http` の `iter()` が返す、`SpatialIdIter` の非同期版。TypeScript では `http` の `iter()` が返す `SpatialIdAsyncIter`。メソッドは `SpatialIdIter` と同じで、それぞれ非同期の列を返す。

| 働き | Rust | TypeScript |
|---|---|---|
| `RangeId`（既定）として走査する | `Stream` | `[Symbol.asyncIterator]()` |
| 内部の `FlexId` のまま走査する（結合した列では使えない） | `flex_ids()` | `flexIds()` |
| `SingleId` に展開して走査する | `single_ids()` | `singleIds()` |
| ズームレベルをそろえて `SingleId` に展開して走査する | `single_ids_at_zoom(z)` | `singleIdsAtZoom(z)` |
| 時間方向に結合した列に切り替える（`iter()` が返したものだけ） | `time_interval(allowed)` | `timeInterval(allowed)` |
