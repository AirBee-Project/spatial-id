# クエリ（`Query`）言語別メソッド対応表

`Query` の公開メソッドと、引数に渡す型・値の言語別対応表。新しい言語を追加したときは列を追加する。

空間の軸に作用する演算の名前は「動作_軸」とし、作用する軸を接尾辞で表す（`_f`・`_x`・`_y`、3軸まとめてなら `_fxy`）。TypeScript では camelCase にする（`shiftF`、`zoomOutFxy`）。

---

## 1. 作成

| 働き | Rust | TypeScript |
|---|---|---|
| 入力源から `Query` を作る | `source.query()`, `Query::from(source)` | `source.query()`, `Query.from(source)` |
| 名前付き入力源から JSON 化できる `Query` を作る | `Query::named(name, source)`, `Query::named_async(name, source)` | `Query.from(source, name, valueType)` |
| 名前と型だけの未バインド入力から `Query` を作る | `Query::input::<V>(name)` | `Query.input(name, valueType)` |
| 同期で評価できる入力源だけを含む | `Query<V, ReadSync>` | `Query<V, ReadSync>` |
| 非同期でしか評価できない入力源（HTTP など）を含む | `Query<V, ReadAsync>` | `Query<V, ReadAsync>` |
| 未バインドの入力を含む（評価不可） | `Query<V, Template>` | `Query<V, Template>` |
| `Query` を JSON 文字列へ書き出す | `to_json()` | `toJson()` |
| JSON 文字列から入力源を結びつけて `Query` を復元する | `Query::<V, Template>::from_json(json)?.bind(name, source).build()` / `build_async()` | `Query.fromJson(json, sources)` |

`source.query()` を使うには、Rust では `Source` トレイトを、TypeScript では `query` モジュールを import する。

---

## 2. 単項演算

| 働き | Rust | TypeScript |
|---|---|---|
| F 方向へ平行移動する | `shift_f(z, index)` | `shiftF(z, index)` |
| X 方向へ平行移動する | `shift_x(z, index)` | `shiftX(z, index)` |
| Y 方向へ平行移動する | `shift_y(z, index)` | `shiftY(z, index)` |
| 空間3軸のズームレベルを下げ、同じ親にまとまる値を1つにする | `zoom_out_fxy(z, policy)` | `zoomOutFxy(z, policy)` |
| F 方向へ押し出す | `extrude_f(z, start_f, end_f, policy)` | `extrudeF(z, start, end, policy)` |
| X 方向へ押し出す | `extrude_x(z, start_x, end_x, policy)` | `extrudeX(z, start, end, policy)` |
| Y 方向へ押し出す | `extrude_y(z, start_y, end_y, policy)` | `extrudeY(z, start, end, policy)` |
| F 方向へ値を減らしながら広げる | `falloff_f(z, radius, direction, pattern, policy)` | `falloffF(z, radius, policy, { direction, pattern })` |
| X 方向へ値を減らしながら広げる | `falloff_x(z, radius, direction, pattern, policy)` | `falloffX(z, radius, policy, { direction, pattern })` |
| Y 方向へ値を減らしながら広げる | `falloff_y(z, radius, direction, pattern, policy)` | `falloffY(z, radius, policy, { direction, pattern })` |
| 対応表に従って値を変換し、表にない値は既定値に変換する | `remap_or(table, default)` | `remapOr(table, defaultValue)` |

`falloff_*` の `direction` は Rust では `Option<Side>`（`None` で両側）、TypeScript では `"lower"` / `"upper"`（省くと両側）で渡す。

---

## 3. 二項演算

| 働き | Rust | TypeScript |
|---|---|---|
| 重ね合わせ、重なる部分の値を `policy` で1つにする | `merge(other, policy)` | `merge(other, policy)` |

---

## 4. 評価

| 働き | Rust | TypeScript |
|---|---|---|
| パラメーターがすべて正しいかを確かめる | `validate()` | `validate()` |
| 評価し、`targets` の中にある部分を返す | `get(targets)` | `get(targets?)` |
| 評価し、`targets` と重なる要素を切り取らずに返す | `get_overlapping(targets)` | `getOverlapping(targets?)` |
| 評価を途中で打ち切れるようにする | 読むのをやめるか、`Stream` を drop する | `get(targets, { signal })`, `getOverlapping(targets, { signal })`（`AbortSignal`） |
| 結果を `FlexId` で受け取る | `QueryOutput::flex_ids()` | `SpatialIdIter.flexIds()` |
| 結果を `SingleId` に展開して受け取る | `QueryOutput::single_ids()` | `SpatialIdIter.singleIds()` |
| 全体を評価して `SpatialIdMap` にする | `get(..).collect::<Result<SpatialIdMap<_>, _>>()` | `toMap(options?)` |
| 全体を評価して `SpatialIdSet` にする | `get(..).collect::<Result<SpatialIdSet, _>>()`（値が `()` のとき） | `toSet(options?)` |
| `ReadAsync` の `Query` を評価する | `QueryOutput` を `Stream` として読む | 評価の結果を `Promise` で受け取る |

---

## 5. 引数に渡す型・値

### 5.1 `MergePolicy`

| 働き | Rust | TypeScript |
|---|---|---|
| 後から来た値で上書きする | `Overwrite` | `"overwrite"` |
| 先にあった値を残す | `KeepExisting` | `"keepExisting"` |
| 合計し、整数型では型の最大値で止める | `Sum` | `"sum"` |
| 最大値を取る | `Max` | `"max"` |
| 最小値を取る | `Min` | `"min"` |
| 平均を取る | `Average` | `"average"` |
| 先にあった値から引き、0 を下回るときは 0 にする | `SaturatingSub` | `"saturatingSub"` |

TypeScript では、`"overwrite"` と `"keepExisting"` のほかは値が数値の `Query` でだけ使える。

### 5.2 `FalloffPattern`

| 働き | Rust | TypeScript |
|---|---|---|
| 距離に比例して減らす | `FalloffPattern::Linear` | `"linear"` |
| 近くではゆっくり、遠くで急に減らす | `FalloffPattern::QuadraticIn` | `"quadraticIn"` |
| 近くで急に、遠くではゆっくり減らす | `FalloffPattern::QuadraticOut` | `"quadraticOut"` |
