# `SpatialIdSet`

## 挿入する

`insert` は [`SpatialId`](crate::SpatialId) を実装した型を受け取るので、`SingleId` と `RangeId` を混ぜて入れられる。

中身を確かめるには `iter().single_ids()` を使う。集合を `SingleId` に展開して返す。

```rust
# fn main() -> Result<(), spatial_id::Error> {
use spatial_id::collection::mem::SpatialIdSet;
use spatial_id::{RangeId, SingleId};

let mut set = SpatialIdSet::new();
set.insert(SingleId::new(20, 9, 931389, 412900)?);
set.insert(RangeId::new(20, 9, [931390, 931391], 412900)?);

for id in set.iter().single_ids() {
    println!("{id},");
}
# Ok(())
# }
```

```console
20/9/931389/412900,
20/9/931390/412900,
20/9/931391/412900,
```

展開せずに取り出すときは `iter` を使う。
内部でまとまっている単位ごとに `RangeId` で返る。

```rust
# fn main() -> Result<(), spatial_id::Error> {
# use spatial_id::collection::mem::SpatialIdSet;
# use spatial_id::{RangeId, SingleId};
# let mut set = SpatialIdSet::new();
# set.insert(SingleId::new(20, 9, 931389, 412900)?);
# set.insert(RangeId::new(20, 9, [931390, 931391], 412900)?);
for range in set.iter() {
    println!("{range},");
}
# Ok(())
# }
```

```console
20/9/931389/412900,
20/9/931390:931391/412900,
```

## 取得する

`get` は、指定した範囲と重なる部分のうち、集合に実際に含まれる部分だけを返す。
戻り値は `RangeId` で返る。

```rust
# fn main() -> Result<(), spatial_id::Error> {
# use spatial_id::collection::mem::SpatialIdSet;
# use spatial_id::{RangeId, SingleId};
# let mut set = SpatialIdSet::new();
# set.insert(SingleId::new(20, 9, 931389, 412900)?);
# set.insert(RangeId::new(20, 9, [931390, 931391], 412900)?);
// 931390〜931392 を問い合わせる。931392 は集合に含まれない
let target = RangeId::new(20, 9, [931390, 931392], 412900)?;
for found in set.get(target) {
    println!("{found},");
}
# Ok(())
# }
```

```console
20/9/931390:931391/412900,
```

![集合（青）と問い合わせる範囲（橙）から、重なる部分（紫）だけが返る][collection_get]

## 削除する

`remove` は、指定した範囲と重なる部分を集合から取り除き、取り除いた部分を返す。

```rust
# fn main() -> Result<(), spatial_id::Error> {
# use spatial_id::collection::mem::SpatialIdSet;
# use spatial_id::{RangeId, SingleId};
# let mut set = SpatialIdSet::new();
# set.insert(SingleId::new(20, 9, 931389, 412900)?);
# set.insert(RangeId::new(20, 9, [931390, 931391], 412900)?);
let target = RangeId::new(20, 9, [931389, 931390], 412900)?;
for removed in set.remove(target) {
    println!("{removed},");
}

// 931391 だけが残る
for rest in set.iter().single_ids() {
    println!("{rest},");
}
# Ok(())
# }
```

```console
20/9/931389/412900,
20/9/931390/412900,
20/9/931391/412900,
```

## 集合演算

`SpatialIdSet` は `|`（和）・`&`（積）・`-`（差）の演算子に対応している。
東京駅の空間IDを中心に、X 方向に3個並んだ集合 `a` と、Y 方向に3個並んだ集合 `b` で試す。

```rust
# fn main() -> Result<(), spatial_id::Error> {
use spatial_id::collection::mem::SpatialIdSet;
use spatial_id::RangeId;

let mut a = SpatialIdSet::new();
a.insert(RangeId::new(20, 9, [931388, 931390], 412900)?);

let mut b = SpatialIdSet::new();
b.insert(RangeId::new(20, 9, 931389, [412899, 412901])?);

let print_ids = |s: SpatialIdSet| {
    for id in s.iter().single_ids() {
        println!("{id},");
    }
};

// 和（十字形の5個）・積（中心の1個）・差（a から中心を除いた2個）の順に出力する
print_ids(&a | &b);
println!();
print_ids(&a & &b);
println!();
print_ids(&a - &b);
# Ok(())
# }
```

```console
20/9/931389/412899,
20/9/931388/412900,
20/9/931389/412900,
20/9/931389/412901,
20/9/931390/412900,

20/9/931389/412900,

20/9/931388/412900,
20/9/931390/412900,
```

| 和 `&a \| &b` | 積 `&a & &b` | 差 `&a - &b` |
| :---: | :---: | :---: |
| ![和][query_merge] | ![積][query_intersection] | ![差][query_difference] |

図は、青の集合と橙の集合（各図の左）から求めた結果（右）である。

# `SpatialIdMap`

`SpatialIdMap<V>` は、空間IDごとに値 `V` を持つ。
値の型には [`PartialEq`] と [`Clone`] が必要である。

## 挿入する

`insert` は、すでに値がある場所も上書きする。
`upsert` は、まだ値がない場所にだけ挿入する。

```rust
# fn main() -> Result<(), spatial_id::Error> {
use spatial_id::collection::mem::SpatialIdMap;
use spatial_id::SingleId;

let mut map: SpatialIdMap<u32> = SpatialIdMap::new();
map.insert(SingleId::new(20, 9, 931389, 412900)?, 30);
map.insert(SingleId::new(20, 9, 931390, 412900)?, 80);

map.upsert(SingleId::new(20, 9, 931389, 412900)?, 99); // 値があるので変わらない
map.upsert(SingleId::new(20, 9, 931391, 412900)?, 80); // 新しく入る

for (id, v) in map.iter().single_ids() {
    println!("({id}, {v}),");
}
# Ok(())
# }
```

```console
(20/9/931389/412900, 30),
(20/9/931390/412900, 80),
(20/9/931391/412900, 80),
```

同じ値を持つ空間IDは、まとめられる部分が自動で1つにまとまる。

```rust
# fn main() -> Result<(), spatial_id::Error> {
# use spatial_id::collection::mem::SpatialIdMap;
# use spatial_id::SingleId;
# let mut map: SpatialIdMap<u32> = SpatialIdMap::new();
# map.insert(SingleId::new(20, 9, 931389, 412900)?, 30);
# map.insert(SingleId::new(20, 9, 931390, 412900)?, 80);
# map.insert(SingleId::new(20, 9, 931391, 412900)?, 80);
for (range, v) in map.iter() {
    println!("({range}, {v}),");
}
# Ok(())
# }
```

```console
(20/9/931389/412900, 30),
(20/9/931390:931391/412900, 80),
```

## 取得する

`get` は `SpatialIdSet` と同じく、指定した範囲と重なる部分を値と組にして返す。

```rust
# fn main() -> Result<(), spatial_id::Error> {
# use spatial_id::collection::mem::SpatialIdMap;
# use spatial_id::{RangeId, SingleId};
# let mut map: SpatialIdMap<u32> = SpatialIdMap::new();
# map.insert(SingleId::new(20, 9, 931389, 412900)?, 30);
# map.insert(SingleId::new(20, 9, 931390, 412900)?, 80);
# map.insert(SingleId::new(20, 9, 931391, 412900)?, 80);
let target = RangeId::new(20, 9, [931389, 931390], 412900)?;
for (range, v) in map.get(target) {
    println!("({range}, {v}),");
}
# Ok(())
# }
```

```console
(20/9/931389/412900, 30),
(20/9/931390/412900, 80),
```

## 削除する

`remove` は、指定した範囲と重なる部分をマップから取り除き、取り除いた部分を値と組にして返す。

```rust
# fn main() -> Result<(), spatial_id::Error> {
# use spatial_id::collection::mem::SpatialIdMap;
# use spatial_id::SingleId;
# let mut map: SpatialIdMap<u32> = SpatialIdMap::new();
# map.insert(SingleId::new(20, 9, 931389, 412900)?, 30);
# map.insert(SingleId::new(20, 9, 931390, 412900)?, 80);
# map.insert(SingleId::new(20, 9, 931391, 412900)?, 80);
for (range, v) in map.remove(SingleId::new(20, 9, 931390, 412900)?) {
    println!("({range}, {v}),");
}
println!();

for (id, v) in map.iter().single_ids() {
    println!("({id}, {v}),");
}
# Ok(())
# }
```

```console
(20/9/931390/412900, 80),

(20/9/931389/412900, 30),
(20/9/931391/412900, 80),
```

## 時間を持つ空間IDを読み出す

時空間ID は、内部では2の冪乗の秒数の区間に分けて持つ。
そのため `iter` は、1時間ぶんの ID を入れても `_8/...` や `_2048/...` のような断片に分けて返す。

`iter().time_interval(allowed)` は、空間の形と値が同じで時間方向に隣り合う要素を最長まで結合して返す。
`{i}` には、`allowed` の候補のうち区間を割り切る最も粗い単位を使う。
暦の単位（日・時・分・秒）で読むなら [`AllowedIntervals::calendar`](crate::time::AllowedIntervals::calendar) を渡す。
全件を集めずに、読んだ分だけ結合を進める。

```rust
# fn main() -> Result<(), spatial_id::Error> {
use spatial_id::collection::mem::SpatialIdMap;
use spatial_id::time::{AllowedIntervals, Interval};
use spatial_id::SingleId;

let base = SingleId::new(20, 9, 931389, 412900)?;
let mut map: SpatialIdMap<u32> = SpatialIdMap::new();
map.insert(base.time_with(Interval::HOUR, 491666)?, 30);
map.insert(base.time_with(Interval::HOUR, 491667)?, 30);
map.insert(base.time_with(Interval::HOUR, 491668)?, 80);

println!("{}", map.iter().count());
for (range, v) in map.iter().time_interval(AllowedIntervals::calendar()) {
    println!("({range}, {v}),");
}
# Ok(())
# }
```

```console
17
(20/9/931389/412900_3600/491666:491667, 30),
(20/9/931389/412900_3600/491668, 80),
```

`single_ids` を続けると、各区間を `{i}` の単位ごとの `SingleId` に展開する。
空間のズームレベルをそろえるには `single_ids_at_zoom(z)` を使う。`z` には数値も `max_zoomlevel()` の値も渡せる。`z` より細かい要素に来ると、そこで `Err` を返して終わる。

```rust
# fn main() -> Result<(), spatial_id::Error> {
# use spatial_id::collection::mem::SpatialIdMap;
# use spatial_id::time::{AllowedIntervals, Interval};
# use spatial_id::SingleId;
# let base = SingleId::new(20, 9, 931389, 412900)?;
# let mut map: SpatialIdMap<u32> = SpatialIdMap::new();
# map.insert(base.time_with(Interval::HOUR, 491666)?, 30);
# map.insert(base.time_with(Interval::HOUR, 491667)?, 30);
# map.insert(base.time_with(Interval::HOUR, 491668)?, 80);
for (id, v) in map.iter().time_interval(AllowedIntervals::calendar()).single_ids() {
    println!("({id}, {v}),");
}
# Ok(())
# }
```

```console
(20/9/931389/412900_3600/491666, 30),
(20/9/931389/412900_3600/491667, 30),
(20/9/931389/412900_3600/491668, 80),
```

# JSON への保存と復元

`SpatialIdSet` と `SpatialIdMap` を [空間ID JSON スキーマ](https://airbee-project.github.io/schemas/json/v1.0.json) の形式で読み書きできる。
`serde` に対応しているので、`serde_json` でそのまま文字列にできる。

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use spatial_id::collection::mem::SpatialIdMap;
use spatial_id::SingleId;

let mut map: SpatialIdMap<u32> = SpatialIdMap::new();
map.insert(SingleId::new(20, 9, 931389, 412900)?, 30);
map.insert(SingleId::new(20, 9, 931391, 412900)?, 80);

let json = serde_json::to_string(&map)?;
let restored: SpatialIdMap<u32> = serde_json::from_str(&json)?;

for (id, v) in restored.iter().single_ids() {
    println!("({id}, {v}),");
}
# Ok(())
# }
```

```console
(20/9/931389/412900, 30),
(20/9/931391/412900, 80),
```

書き出した JSON では、同じ値を持つ空間IDが `value` 配列の1つの要素を `ref` で参照する。
値の重複が省かれるので、ファイルが小さくなる。

```json
{
  "$schema": "https://airbee-project.github.io/schemas/json/v1.0.json",
  "meta": { "version": "v1.0", "description": "" },
  "option": {},
  "data": [
    {
      "name": "",
      "value": [30, 80],
      "ids": [
        { "z": 20, "f": [9], "x": [931389], "y": [412900], "ref": 0 },
        { "z": 20, "f": [9], "x": [931391], "y": [412900], "ref": 1 }
      ]
    }
  ]
}
```
