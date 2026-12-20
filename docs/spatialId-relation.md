# SpatialId

`F`×`X`×`Y`×`T` の空間IDを表した場合の相互変換

```mermaid
graph TB

SingleId((SingleId))
FlexId((FlexId))
RangeId((RangeId))

%% 1:1 の変換
SingleId -->|1| RangeId
FlexId -->|1| RangeId

%% 1:多 の変換
SingleId -->|"O(log T)"| FlexId
RangeId -->|"F×X×Y×T"| SingleId
RangeId -->|"O(log F × log X × log Y × log T)"| FlexId
FlexId -->|"F×X×Y"| SingleId
```

## Rust

### `From<T>`

1:1 の変換を行う。下記の変換を実装している（それぞれ所有値と参照の両方）。

- `impl From<SingleId> for RangeId` / `impl From<&SingleId> for RangeId`
- `impl From<FlexId> for RangeId` / `impl From<&FlexId> for RangeId`

`SingleId` は任意の秒数の `Interval` を持てる一方、`FlexId` は 1 つの `TimeSegment` しか持てないため、`From<SingleId> for FlexId` は実装していない。1 つに収まる場合の変換には `TryFrom`、一般の変換には `SingleId::flex_ids` を使う。

### `TryFrom<T>`

条件を満たし 1:1 で変換できる場合のみ `Ok` を返し、複数への分解が必要な場合は `Err(Error::SpatialId(SpatialIdError::NotSingle { .. }))` を返す（それぞれ所有値と参照の両方）。

- `impl TryFrom<RangeId> for SingleId` / `impl TryFrom<&RangeId> for SingleId`
  - `f`・`x`・`y`・`t` の各範囲がすべて幅 1 のときに成功する。
- `impl TryFrom<FlexId> for SingleId` / `impl TryFrom<&FlexId> for SingleId`
  - 空間 3 軸のズームレベルがすべて一致するときに成功する（時間は常に 1 つの `TimeSegment`）。
- `impl TryFrom<SingleId> for FlexId` / `impl TryFrom<&SingleId> for FlexId`
  - 時間指定がない場合、または時間が 1 つの `TimeSegment` に収まるときに成功する。
- `impl TryFrom<RangeId> for FlexId` / `impl TryFrom<&RangeId> for FlexId`
  - 空間 3 軸がそれぞれ単一の 2 分岐ブロック、時間軸が 1 つの `TimeSegment` に収まるときに成功する。

### `SpatialId::single_ids` / `SpatialId::flex_ids`

1:多 の変換を行う（`SpatialId` トレイトおよび各型の固有メソッドとして提供）。

- `RangeId::single_ids`
  - 共通ズームレベルで `F×X×Y×T` の全展開を行う。
- `FlexId::single_ids`
  - 空間 3 軸の最大ズームレベルに合わせて `F×X×Y` の全展開を行う（時間は 1 つの `TimeSegment` のまま）。
- `SingleId::flex_ids`
  - 空間部分は単一のまま、時間部分を `TimeSegment` に分解して返す（時間指定がない場合、または 1 つの `TimeSegment` に収まる場合は 1 つ）。
- `RangeId::flex_ids`
  - 空間 3 軸の 2 分岐ブロックと時間軸の `TimeSegment` の直積を返す。

単一の要素を返すもの（出力は 1 つ）:

- `SingleId::single_ids`
- `FlexId::flex_ids`

## TypeScript

`SpatialIdBase` および各クラス（`SingleId`・`RangeId`・`FlexId`）で同じ変換を提供する。

- 1:1 変換: `toRangeId()`
- 条件付き 1:1 変換: `toSingleId()` / `toFlexId()`（複数への分解が必要な場合は `SpatialIdError`（`kind: "NotSingle"`）を投げる）
- 1:多 変換: `singleIds()` / `flexIds()`（`[Symbol.iterator]()` は `flexIds()` の別名）
