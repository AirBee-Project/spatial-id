# Changelog

## [0.1.0](https://github.com/AirBee-Project/spatial-id/compare/ts-v0.0.2...ts-v0.1.0) (2026-12-20)


### ⚠ BREAKING CHANGES

* **query:** Sourceをsealed化しQueryIterを隠す
* **ts:** timeIntervalで時間方向に結合 ([#675](https://github.com/AirBee-Project/spatial-id/issues/675))
* **collection:** disk::SpatialIdSet、http::SpatialIdSet と TS の collection/http の SpatialIdSet を消した。集合は SpatialIdMap<()>（TS では "empty"）で扱う。
* **collection:** disk 形式のバージョンを 2 に上げた。バージョン 1 のファイルは開けない。
* SpatialIdMapから集合演算を削除
* temporal_id featureを削除
* **query:** CancellationTokenを削除
* **query:** shift_fxyを削除
* **ts:** filterMapValuesを削除
* **query:** 値だけの写像を整理
* **ts:** SpatialIdMap と Query の値は、安全な整数の number、string、boolean、undefined だけになる。小数の number と null は TypeError になる。
* geometryをWasm化し並列初期化をルートへ移動

### Added

* **collection:** SetとMap&lt;()&gt;の相互変換を追加 ([03653bd](https://github.com/AirBee-Project/spatial-id/commit/03653bd4e129bace77a02a811cf51ed4591916ec))
* **collection:** SetとMap&lt;()&gt;の相互変換を追加 ([f22a7f8](https://github.com/AirBee-Project/spatial-id/commit/f22a7f8ba984b3a9974f56acfc0d74b7cc3ce2aa))
* **collection:** バリアントを専用ページで固定する ([9f71973](https://github.com/AirBee-Project/spatial-id/commit/9f7197333be1494b68b9b0b58fb52d5b3a9f827f))
* **collection:** 列挙型の値を保存できるようにする ([770ec8a](https://github.com/AirBee-Project/spatial-id/commit/770ec8a16c8554c98544cde3dd409b9e3970b23c))
* **collection:** 列挙型を名前で照合して開く ([2748012](https://github.com/AirBee-Project/spatial-id/commit/274801294fc23c587da48e5973e6b7f53cf7191e))
* **disk:** DiskValueの型名を言語中立に変更 ([7f24188](https://github.com/AirBee-Project/spatial-id/commit/7f241888db686e5fc3c1fc8d74291546902249cc))
* **disk:** DiskValueの型名を言語中立に変更 ([b62509f](https://github.com/AirBee-Project/spatial-id/commit/b62509f5ad09d9c34f3c99d1ee649bed4e87edcb))
* geometryをWasm化し並列初期化をルートへ移動 ([1f898f4](https://github.com/AirBee-Project/spatial-id/commit/1f898f4c14b9f22cd078c878d97964a1793df77e))
* **id:** 空間ID間のTryFrom変換とドキュメントを追加 ([368b50f](https://github.com/AirBee-Project/spatial-id/commit/368b50fda64d28db4968db3423f52e85ad764a0b))
* **query:** shift_fxyを削除 ([2276870](https://github.com/AirBee-Project/spatial-id/commit/2276870313590c2bac745bab4957f096ad1dec5f))
* **query:** 値だけの写像を整理 ([cc85419](https://github.com/AirBee-Project/spatial-id/commit/cc85419cb3be693010a8e55fc41d880c7457022a))
* **query:** 対応表で値を変換するremap_orを追加 ([a8d2742](https://github.com/AirBee-Project/spatial-id/commit/a8d27429cf46c1b0c1ee3fed575818b2eb7ea72a))
* **query:** 対応表で値を変換するremap_orを追加 ([f5d1a59](https://github.com/AirBee-Project/spatial-id/commit/f5d1a59d124456bafd5215fca3ba5bcf296ed9d0))
* **query:** 演算子をserdeで読み書き可能に ([6db2b78](https://github.com/AirBee-Project/spatial-id/commit/6db2b780ed974ffc8e0e9cf0929d465f642a83dc))
* **query:** 演算子をserdeで読み書き可能に ([4982695](https://github.com/AirBee-Project/spatial-id/commit/49826956f2f4555e64beab8446ae4c0af67e21d3))
* shapesの退化形状に対する対応 ([3fcf4fb](https://github.com/AirBee-Project/spatial-id/commit/3fcf4fb747407419a8f7c1710041a127a1a5ca65))
* **ts:** filterMapValuesを削除 ([b065d33](https://github.com/AirBee-Project/spatial-id/commit/b065d3336f4814b6db1471cbe8bb781a78569b46))
* **ts:** HTTP版でemptyの値を読めるようにする ([37effc2](https://github.com/AirBee-Project/spatial-id/commit/37effc2ab2c0f1992110b8ccd99cdf1225ba964e))
* **ts:** timeIntervalで時間方向に結合 ([#675](https://github.com/AirBee-Project/spatial-id/issues/675)) ([cce5cb0](https://github.com/AirBee-Project/spatial-id/commit/cce5cb01365334ebcfe5878c7080a4b288c219a9))
* **ts:** コレクションにquery()を追加 ([f16d014](https://github.com/AirBee-Project/spatial-id/commit/f16d014a4747c94d1f02c61c60ec818f0d1a8780))
* **ts:** 値をDiskValueの型に限定 ([41dde62](https://github.com/AirBee-Project/spatial-id/commit/41dde62ea1869f0d30061876ef4c3ea059e389cf))
* **ts:** 空間IDのtoSingleIdとtoFlexIdを追加 ([fdba792](https://github.com/AirBee-Project/spatial-id/commit/fdba792a5816623cf02dc94a1a7b39d3e1fd6026))
* **ts:** 退化形状の扱いをRust版に統一 ([9bfd2dc](https://github.com/AirBee-Project/spatial-id/commit/9bfd2dc5df892761a6a8678705c71b596892e8e0))


### Fixed

* CIのWasmパスとルート型定義を修正 ([93e3d58](https://github.com/AirBee-Project/spatial-id/commit/93e3d5867835bca87a688ebfbca18b22059bb39c))
* **ts:** package.jsonのメタデータを修正 ([35f4035](https://github.com/AirBee-Project/spatial-id/commit/35f4035d2736ea0b8a9ff5bc04bb4c00ee01adb3))
* **ts:** package.jsonのメタデータを修正 ([a457b01](https://github.com/AirBee-Project/spatial-id/commit/a457b01d4f298b9d77ddf3774811404a81c81c9d))
* **wasm:** talc更新とwasmクレートのfmt修正 ([7484371](https://github.com/AirBee-Project/spatial-id/commit/748437119ea1acaf91204181fc2bc9e9fb2a7475))
* **wasm:** 中断をAbortableで行う ([00b2461](https://github.com/AirBee-Project/spatial-id/commit/00b2461b29157f0a5bd7da695259551094ef1bcf))
* **wasm:** 中断をAbortableで行う ([968aed4](https://github.com/AirBee-Project/spatial-id/commit/968aed42a82a8a0e0b2e755f782ab333c2cd8661))
* リポジトリ名の変更に合わせてURLを更新 ([1f2c1d1](https://github.com/AirBee-Project/spatial-id/commit/1f2c1d1dbe936aa8dbe5596afe1f6a02cd788c64))
* リポジトリ名の変更に合わせてURLを更新 ([f2b764e](https://github.com/AirBee-Project/spatial-id/commit/f2b764ea60748181df77075db2cb930fbcaaa81f))


### Changed

* **collection:** disk と http の SpatialIdSet を消す ([642d1fc](https://github.com/AirBee-Project/spatial-id/commit/642d1fced3057cb380ac788c7ae83cbb299c4da5))
* **collection:** open_enumを廃止しvalue_type取得に分離 ([b993bc5](https://github.com/AirBee-Project/spatial-id/commit/b993bc5c7c24b9a569a6fd60f10db9ee3c5b3520))
* **collection:** 不要な実装と重複テストを整理 ([3ba2617](https://github.com/AirBee-Project/spatial-id/commit/3ba2617e60cbd61019f731eb912df4a0e40457e4))
* **collection:** 列挙型APIと検証処理を整理 ([294397f](https://github.com/AirBee-Project/spatial-id/commit/294397f64260431d1ca0460fe8998e002aae6583))
* **query:** CancellationTokenを削除 ([a832638](https://github.com/AirBee-Project/spatial-id/commit/a83263854b8881073ffc889e2088e6b7e9315feb))
* **query:** NodeをQueryNodeに改名 ([38d9f01](https://github.com/AirBee-Project/spatial-id/commit/38d9f019af0d1721e02c9bbd64bd831da79efb5c))
* **query:** NodeをQueryNodeに改名 ([3f7f795](https://github.com/AirBee-Project/spatial-id/commit/3f7f79583a3c236779fe14fd86930790124194f3))
* **query:** QueryPlanをRust本体へ集約 ([9075543](https://github.com/AirBee-Project/spatial-id/commit/90755436103d1e5e5433d8bba987387f02f931b3))
* **query:** QueryPlanをRust本体へ集約 ([cd4d07c](https://github.com/AirBee-Project/spatial-id/commit/cd4d07ca9a5bd6656b62a0a49af2c31a12174306))
* **query:** Queryの差と積の演算を削除 ([61959a9](https://github.com/AirBee-Project/spatial-id/commit/61959a9cafdd0378c6d123b747aff2937a9371ee))
* **query:** Queryの差と積の演算を削除 ([2587418](https://github.com/AirBee-Project/spatial-id/commit/25874188bb3b64e04ff0ec5c2493124511556f89))
* **query:** Sourceをsealed化しQueryIterを隠す ([14da472](https://github.com/AirBee-Project/spatial-id/commit/14da47251f0e7c2c457dca1bca9657c83f9866f5))
* **query:** SpatialIdSetのQuery入力を削除 ([078c46f](https://github.com/AirBee-Project/spatial-id/commit/078c46f75d9769b13f71660393e82f212ee3f91a))
* **query:** SpatialIdSetのQuery入力を削除 ([ddbe297](https://github.com/AirBee-Project/spatial-id/commit/ddbe297982aa7571f4f5e22dc3ce5a409840c386))
* **query:** zoom_outをzoom_out_fxyに改名 ([ae8cd41](https://github.com/AirBee-Project/spatial-id/commit/ae8cd41746dff6660617ebc1b026aa1b59ed99df))
* **query:** 値変換と絞り込みの演算を削除 ([6c4eab2](https://github.com/AirBee-Project/spatial-id/commit/6c4eab2be87be09a593403936404a7861b3b8762))
* **query:** 値変換と絞り込みの演算を削除 ([3135e98](https://github.com/AirBee-Project/spatial-id/commit/3135e985eeb2b571465d908fccd92919ace141d8))
* **query:** 空間演算の命名を統一しquery()を揃える ([dabfaea](https://github.com/AirBee-Project/spatial-id/commit/dabfaea3f9739cadfe32bda078001bfe086ca71a))
* SpatialIdMapから集合演算を削除 ([4635fa8](https://github.com/AirBee-Project/spatial-id/commit/4635fa80ae6360ef2064a9f5e1c25b5eda9fee65))
* temporal_id featureを削除 ([3e9d725](https://github.com/AirBee-Project/spatial-id/commit/3e9d7250bef038791c7a955bc75045e2a3b42254))
* **ts:** 空間IDのメソッド名をRustと統一 ([c08d13e](https://github.com/AirBee-Project/spatial-id/commit/c08d13ef66819c1dedb5df3b209d49fba684711b))
* **ts:** 空間IDのメソッド名をRustと統一 ([d35a12e](https://github.com/AirBee-Project/spatial-id/commit/d35a12e85bb8ec4183945e811c5af615d914a7fb))

## [0.0.2](https://github.com/AirBee-Project/spatial-id/compare/ts-v0.0.1...ts-v0.0.2) (2026-12-02)


### Added

* spatial-id-ts 0.10.4を取り込む ([b913087](https://github.com/AirBee-Project/spatial-id/commit/b913087edc1432e8149c8024b0d96f892c747007))
* TypeScript版を取り込む ([c36968b](https://github.com/AirBee-Project/spatial-id/commit/c36968b24d1a3ddc4e8e0d0eb6848199c96f601f))
* TypeScript版を取り込む ([42c8bbf](https://github.com/AirBee-Project/spatial-id/commit/42c8bbf1e8f338de2279abe033fd06b91c014313))
