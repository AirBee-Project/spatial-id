# Changelog

このプロジェクトの重要な変更はすべてこのファイルに記録する。

形式は [Keep a Changelog](https://keepachangelog.com/ja/1.1.0/) に基づき、
バージョン番号は [Semantic Versioning](https://semver.org/lang/ja/) に従う。

## [Unreleased]

## [0.2.0](https://github.com/AirBee-Project/spatial-id/compare/v0.1.1...v0.2.0) - 2026-12-20

### Added

- *(tube)* 空の配列の入力を許容しない
- *(tube)* 半径0を許容
- *(sphere)* 半径0を許容
- *(cylinder)* 半径が極端に小さいケースはlineにフォールバックする
- *(geometry)* [**breaking**] 地域メッシュの分割メッシュに対応
- *(collection)* [**breaking**] 時間方向の結合を追加 ([#673](https://github.com/AirBee-Project/spatial-id/pull/673))
- *(query)* 対応表で値を変換するremap_orを追加
- *(plateau)* 徒歩道種別TrackFunctionを追加 ([#671](https://github.com/AirBee-Project/spatial-id/pull/671))
- *(plateau)* 広場種別SquareFunctionを追加 ([#670](https://github.com/AirBee-Project/spatial-id/pull/670))
- *(plateau)* 鉄道種別RailwayFunctionを追加 ([#669](https://github.com/AirBee-Project/spatial-id/pull/669))
- *(plateau)* 交通の名称・作成日・幅員・車線数を追加 ([#668](https://github.com/AirBee-Project/spatial-id/pull/668))
- *(plateau)* 道路LOD詳細区分RoadLodTypeを追加 ([#665](https://github.com/AirBee-Project/spatial-id/pull/665))
- *(plateau)* 道路幅員区分RoadWidthTypeを追加 ([#664](https://github.com/AirBee-Project/spatial-id/pull/664))
- *(plateau)* 道路区間区分RoadSectionTypeを追加 ([#663](https://github.com/AirBee-Project/spatial-id/pull/663))
- *(plateau)* 道路用途TranUsageを追加 ([#662](https://github.com/AirBee-Project/spatial-id/pull/662))
- *(plateau)* 道路種別TranFunctionを追加 ([#661](https://github.com/AirBee-Project/spatial-id/pull/661))
- *(plateau)* [**breaking**] 交通属性をメソッド化しTranClassを刷新 ([#660](https://github.com/AirBee-Project/spatial-id/pull/660))
- *(plateau)* 建築物属性EnumにDiskValueを実装
- IntoSpatialIdsを追加し複数IDに対応
- *(collection)* バリアントを専用ページで固定する
- *(collection)* 列挙型を名前で照合して開く
- *(id)* 空間ID間のTryFrom変換とドキュメントを追加
- *(plateau)* LOD詳細区分LodTypeを追加
- *(plateau)* 地域地区区分のEnumを追加
- *(plateau)* 土地利用区分LandUseTypeを追加
- *(plateau)* 区域区分のEnumを追加
- *(plateau)* 都市計画区域区分UrbanPlanTypeを追加
- *(plateau)* 耐火構造区分のEnumを追加
- *(plateau)* 構造種別BuildingStructureTypeを追加
- *(plateau)* 屋根種別RoofTypeを追加
- *(plateau)* LOD1高さ取得方法Lod1HeightTypeを追加
- *(plateau)* 建築物の形態区分BldgClassを追加
- *(plateau)* [**breaking**] 建築物属性をメソッド化し用途Enumを刷新
- *(collection)* [**breaking**] 列挙型の値を保存できるようにする
- xylinderの高さが0またはほぼ0の時例外処理を施す
- 3点のうち2点以上が至近距離にあるケースを考慮
- *(query)* [**breaking**] shift_fxyを削除
- カノニカル列で、自身より後に出てこないFlexIdの集合を計算できるメソッドを追加
- *(query)* 演算子をserdeで読み書き可能に
- *(query)* [**breaking**] 値だけの写像を整理
- *(disk)* [**breaking**] binary型のDiskValueを削除
- *(disk)* [**breaking**] 128ビット整数のDiskValueを削除
- *(collection)* SetとMap<()>の相互変換を追加
- *(ts)* コレクションにquery()を追加
- *(disk)* DiskValueの型名を言語中立に変更
- JSON入出力をjson featureでstableにする
- PLATEAU の読み込みを no_std にする
- *(geometry)* 数値標高モデル(DEM)の XML を読み込めるようにする
- *(query)* [**breaking**] 結果をcollectで受け取る
- *(collection)* ディスク永続化コレクションを追加
- PLATEAU の CityGML 読み込みを追加

### Changed

- *(http)* 同じページを同時に求めた読み出しで読み込みを共有する
- *(disk)* compact で生きているページをメモリに溜めない
- *(query)* [**breaking**] Sourceをsealed化しQueryIterを隠す
- *(collection)* [**breaking**] 旧時間復元APIを削除 ([#676](https://github.com/AirBee-Project/spatial-id/pull/676))
- *(query)* QueryPlanをRust本体へ集約
- *(query)* 値変換と絞り込みの演算を削除
- *(collection)* open_enumを廃止しvalue_type取得に分離
- *(collection)* 不要な実装と重複テストを整理
- *(collection)* diskとhttpの内部ラッパーを廃止
- *(collection)* 列挙型APIと検証処理を整理
- *(collection)* [**breaking**] disk と http の SpatialIdSet を消す
- *(collection)* [**breaking**] DiskEnum を DiskValue に統合する
- [**breaking**] SpatialIdのmove_*をshift_*へ改名
- [**breaking**] SpatialIdMapから集合演算を削除
- split_shardを削除
- [**breaking**] temporal_id featureを削除
- *(query)* filter_mapを削除
- *(query)* mapを削除
- *(query)* filterを削除
- *(query)* 出力の状態をenumに
- *(query)* 単項演算を1ノード1つに
- *(query)* 入れ子の検証をSourceに移す
- *(query)* [**breaking**] CancellationTokenを削除
- *(query)* NodeをQueryNodeに改名
- *(query)* 木をArcで持ち複製可能に
- *(collection)* DiskValueを閉じる
- *(query)* Queryの差と積の演算を削除
- *(query)* merge_with_defaultを削除
- *(query)* [**breaking**] MergePolicyを外部で実装不可にする
- *(query)* SpatialIdSetのQuery入力を削除
- *(query)* zoom_outをzoom_out_fxyに改名
- JSONをfeatureなしで常に使えるようにする
- *(geometry)* DEM の XML 読み込みを xmlparser に統一する
- PLATEAU を unstable に含める
- *(query)* [**breaking**] Filter系APIと実装を整理
- [**breaking**] 時間のみのメソッドを time_ 接頭辞に改名

### Fixed

- *(sphere)* とても小さな球は点とみなす
- *(geometry)* rough_diskの極小軸アンダーフローを修正
- *(geometry)* 地域メッシュの検証とテストを補強
- *(collection)* 空間キーの衝突を修正
- リポジトリ名の変更に合わせてURLを更新
- geojson を専用 feature に分離

### Other

- Revert "feat(query): 演算子をserdeで読み書き可能に"

## [0.1.1](https://github.com/AirBee-Project/spatial-id/compare/v0.1.0...v0.1.1) - 2026-11-06

### Added

- SpatialId に型判定メソッドを追加

## [0.1.0] - 2026-11-04

### Added

- 初回リリース。
