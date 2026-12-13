# spatial-id-derive

[spatial-id](https://crates.io/crates/spatial-id) の derive マクロです。
このクレートを直接依存に加える必要はありません。`spatial-id` が再公開しているマクロを使ってください。

## `DiskEnum`

列挙型を disk 形式の `SpatialIdMap` の値にできるようにします。
バリアントの名前の一覧をファイルに記録し、値はバリアントの番号で保存します。

```rust
use spatial_id::collection::DiskEnum;

#[derive(Clone, PartialEq, DiskEnum)]
#[disk_enum(rename_all = "lowercase")]
enum Risk {
    Low,
    #[disk_enum(rename = "very-high")]
    VeryHigh,
}
```

- `#[disk_enum(rename_all = "...")]`: すべての名前の書き方を変えます。`lowercase`、`UPPERCASE`、`PascalCase`、`camelCase`、`snake_case`、`SCREAMING_SNAKE_CASE`、`kebab-case`、`SCREAMING-KEBAB-CASE` から選べます。
- `#[disk_enum(rename = "...")]`: バリアントごとに名前を指定します。`rename_all` より優先します。

名前を指定しなければ、識別子がそのまま名前になります。
ファイルを作ったあとにバリアントの並びや名前を変えると、そのファイルは開けなくなります。
