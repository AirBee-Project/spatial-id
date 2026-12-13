# spatial-id-derive

[spatial-id](https://crates.io/crates/spatial-id) の derive マクロです。
このクレートを直接依存に加える必要はありません。`spatial-id` が再公開しているマクロを使ってください。

## `DiskValue`

列挙型に `DiskValue` を実装し、disk 形式の `SpatialIdMap` の値にできるようにします。
バリアントの名前の一覧をファイルを作るときに記録し、値はバリアントの番号で保存します。一覧はあとで変わりません。

```rust
use spatial_id::collection::DiskValue;

#[derive(Clone, DiskValue)]
#[disk_value(rename_all = "lowercase")]
enum Risk {
    Low,
    #[disk_value(rename = "very-high")]
    VeryHigh,
}
```

- `#[disk_value(rename_all = "...")]`: すべての名前の書き方を変えます。`lowercase`、`UPPERCASE`、`PascalCase`、`camelCase`、`snake_case`、`SCREAMING_SNAKE_CASE`、`kebab-case`、`SCREAMING-KEBAB-CASE` から選べます。
- `#[disk_value(rename = "...")]`: バリアントごとに名前を指定します。`rename_all` より優先します。

名前を指定しなければ、識別子がそのまま名前になります（`r#Type` なら `Type`）。
名前の重複、255 バイトを超える名前、名前の合計がファイルに記録できる長さを超えること、バリアントが 0 個または 256 個を超えること、同じ属性の2回の指定は、コンパイルエラーになります。

ファイルを開くときは、バリアントを名前で対応させます。そのため、ファイルを作ったあとにバリアントを並べ替えたり足したりしても、そのファイルを開けます。ただし、足したバリアントの値はそのファイルに書けません。
バリアントの名前を変えたり消したりすると、その名前を記録したファイルは開けなくなります。
