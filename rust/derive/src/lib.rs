#![doc = include_str!("../README.md")]

use core::str::FromStr;
use heck::{
    ToKebabCase, ToLowerCamelCase, ToShoutyKebabCase, ToShoutySnakeCase, ToSnakeCase,
    ToUpperCamelCase,
};
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::ext::IdentExt;
use syn::{Data, DeriveInput, Error, Fields, Ident, LitStr, parse_macro_input};

/// 列挙型に `DiskValue` を実装する。フィールドを持たないバリアントだけの、ジェネリクスのない列挙型に使える。
///
/// バリアントの名前の一覧をファイルに記録し、値はバリアントの番号で書く。
/// 名前は、既定では識別子のまま（`Low` なら `"Low"`、`r#Type` なら `"Type"`）にする。次の属性で変えられる。
///
/// - 列挙型に `#[disk_value(rename_all = "...")]`: すべての名前の書き方を変える。
///   `lowercase`、`UPPERCASE`、`PascalCase`、`camelCase`、`snake_case`、`SCREAMING_SNAKE_CASE`、
///   `kebab-case`、`SCREAMING-KEBAB-CASE` から選ぶ。
/// - バリアントに `#[disk_value(rename = "...")]`: そのバリアントの名前を指定する。`rename_all` より優先する。
///
/// 名前が重複するか、255 バイトを超えるか、名前の合計がファイルに記録できる長さを超えるか、
/// バリアントが 0 個または 256 個を超えるとコンパイルエラーになる。同じ属性を2回書いてもコンパイルエラーになる。
///
/// ファイルを開くときはバリアントを名前で対応させるので、ファイルを作ったあとにバリアントを並べ替えたり足したりしても開ける。
/// ファイルの一覧は作ったときから変わらないので、足したバリアントの値はそのファイルに書けない。
/// バリアントの名前を変えたり消したりすると、その名前を記録したファイルは開けなくなる。
#[proc_macro_derive(DiskValue, attributes(disk_value))]
pub fn derive_disk_value(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    DiskEnum::try_from(input)
        .map_or_else(Error::into_compile_error, ToTokens::into_token_stream)
        .into()
}

/// `DiskValue` を実装する列挙型と、そのバリアントの識別子と名前。
struct DiskEnum {
    ident: Ident,
    variants: Vec<(Ident, String)>,
}

impl DiskEnum {
    // spatial-id がバリアントの名前を「長さ 1 バイト + UTF-8」で並べて記録する、VariantsPage の欄の長さ
    const MAX_VARIANTS_LEN: usize = 4090;
}

impl TryFrom<DeriveInput> for DiskEnum {
    type Error = Error;

    fn try_from(input: DeriveInput) -> syn::Result<Self> {
        let Data::Enum(data) = input.data else {
            return Err(Error::new_spanned(
                input.ident,
                "DiskValue can only be derived for enums",
            ));
        };
        if !input.generics.params.is_empty() {
            return Err(Error::new_spanned(
                input.generics,
                "DiskValue cannot be derived for generic enums",
            ));
        }
        if data.variants.is_empty() {
            return Err(Error::new_spanned(
                input.ident,
                "DiskValue requires at least one variant",
            ));
        }
        // ファイルには番号を 1 バイトで書く
        if data.variants.len() > 1 << u8::BITS {
            return Err(Error::new_spanned(
                input.ident,
                "DiskValue supports at most 256 variants",
            ));
        }

        let mut rename_all = None;
        for attr in input
            .attrs
            .iter()
            .filter(|a| a.path().is_ident("disk_value"))
        {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("rename_all") {
                    if rename_all.is_some() {
                        return Err(meta.error("duplicate `rename_all`"));
                    }
                    let lit = meta.value()?.parse::<LitStr>()?;
                    rename_all = Some(
                        lit.value()
                            .parse::<RenameAll>()
                            .map_err(|msg| Error::new_spanned(&lit, msg))?,
                    );
                    Ok(())
                } else {
                    Err(meta.error("expected `rename_all`"))
                }
            })?;
        }

        let mut variants: Vec<(Ident, String)> = Vec::with_capacity(data.variants.len());
        for variant in data.variants {
            if !matches!(variant.fields, Fields::Unit) {
                return Err(Error::new_spanned(
                    variant.fields,
                    "DiskValue variants must not have fields",
                ));
            }
            let mut rename = None;
            for attr in variant
                .attrs
                .iter()
                .filter(|a| a.path().is_ident("disk_value"))
            {
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("rename") {
                        if rename.is_some() {
                            return Err(meta.error("duplicate `rename`"));
                        }
                        rename = Some(meta.value()?.parse::<LitStr>()?.value());
                        Ok(())
                    } else {
                        Err(meta.error("expected `rename`"))
                    }
                })?;
            }
            let ident = variant.ident.unraw().to_string();
            let name = rename.unwrap_or_else(|| match &rename_all {
                Some(rename_all) => rename_all.apply(&ident),
                None => ident,
            });
            // 名前は長さ 1 バイトに続けて書く
            if name.len() > usize::from(u8::MAX) {
                return Err(Error::new_spanned(
                    variant.ident,
                    "DiskValue variant names must be at most 255 bytes",
                ));
            }
            if variants.iter().any(|(_, other)| *other == name) {
                return Err(Error::new_spanned(
                    variant.ident,
                    format!("duplicate DiskValue variant name `{name}`"),
                ));
            }
            variants.push((variant.ident, name));
        }
        if variants
            .iter()
            .map(|(_, name)| 1 + name.len())
            .sum::<usize>()
            > Self::MAX_VARIANTS_LEN
        {
            return Err(Error::new_spanned(
                &input.ident,
                format!(
                    "DiskValue variant names must fit in {} bytes in total, counting 1 byte per name for its length",
                    Self::MAX_VARIANTS_LEN
                ),
            ));
        }
        Ok(DiskEnum {
            ident: input.ident,
            variants,
        })
    }
}

impl ToTokens for DiskEnum {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let ident = &self.ident;
        let (variants, names): (Vec<_>, Vec<_>) = self.variants.iter().cloned().unzip();
        let indexes: Vec<u8> = (0..=u8::MAX).take(variants.len()).collect();
        tokens.extend(quote! {
            impl ::spatial_id::__private::Sealed for #ident {}

            impl ::spatial_id::collection::DiskValue for #ident {
                fn value_type() -> ::spatial_id::collection::ValueType {
                    ::spatial_id::collection::ValueType::Enum(::spatial_id::__private::vec![
                        #(::spatial_id::__private::String::from(#names)),*
                    ])
                }

                fn encode(&self) -> impl ::core::convert::AsRef<[u8]> {
                    [match self { #(Self::#variants => #indexes,)* }]
                }

                fn decode(bytes: &[u8]) -> ::core::result::Result<Self, ::spatial_id::StorageError> {
                    match bytes {
                        #([#indexes] => ::core::result::Result::Ok(Self::#variants),)*
                        _ => ::core::result::Result::Err(::spatial_id::StorageError::Corrupt),
                    }
                }
            }
        });
    }
}

/// `rename_all` で指定する名前の書き方。
enum RenameAll {
    Lower,
    Upper,
    Pascal,
    Camel,
    Snake,
    ScreamingSnake,
    Kebab,
    ScreamingKebab,
}

impl RenameAll {
    fn apply(&self, ident: &str) -> String {
        match self {
            RenameAll::Lower => ident.to_lowercase(),
            RenameAll::Upper => ident.to_uppercase(),
            RenameAll::Pascal => ident.to_upper_camel_case(),
            RenameAll::Camel => ident.to_lower_camel_case(),
            RenameAll::Snake => ident.to_snake_case(),
            RenameAll::ScreamingSnake => ident.to_shouty_snake_case(),
            RenameAll::Kebab => ident.to_kebab_case(),
            RenameAll::ScreamingKebab => ident.to_shouty_kebab_case(),
        }
    }
}

impl FromStr for RenameAll {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "lowercase" => RenameAll::Lower,
            "UPPERCASE" => RenameAll::Upper,
            "PascalCase" => RenameAll::Pascal,
            "camelCase" => RenameAll::Camel,
            "snake_case" => RenameAll::Snake,
            "SCREAMING_SNAKE_CASE" => RenameAll::ScreamingSnake,
            "kebab-case" => RenameAll::Kebab,
            "SCREAMING-KEBAB-CASE" => RenameAll::ScreamingKebab,
            _ => {
                return Err(
                    "unknown rename_all; expected one of `lowercase`, `UPPERCASE`, `PascalCase`, \
                     `camelCase`, `snake_case`, `SCREAMING_SNAKE_CASE`, `kebab-case`, `SCREAMING-KEBAB-CASE`",
                );
            }
        })
    }
}

/// コンパイルエラーになる入力。
///
/// バリアントが 0 個:
/// ```compile_fail
/// #[derive(Clone, spatial_id::collection::DiskValue)]
/// enum Empty {}
/// ```
///
/// 同じ属性を2回書く:
/// ```compile_fail
/// #[derive(Clone, spatial_id::collection::DiskValue)]
/// #[disk_value(rename_all = "lowercase", rename_all = "UPPERCASE")]
/// enum Risk { Low }
/// ```
///
/// ```compile_fail
/// #[derive(Clone, spatial_id::collection::DiskValue)]
/// enum Risk {
///     #[disk_value(rename = "a", rename = "b")]
///     Low,
/// }
/// ```
///
/// 名前の重複:
/// ```compile_fail
/// #[derive(Clone, spatial_id::collection::DiskValue)]
/// enum Risk {
///     #[disk_value(rename = "low")]
///     High,
///     #[disk_value(rename = "low")]
///     Low,
/// }
/// ```
///
/// 名前の合計が記録できる長さを超える（1 + 254 バイトの名前 17 個で 4335 バイト）:
/// ```compile_fail
/// #[derive(Clone, spatial_id::collection::DiskValue)]
/// enum Risk {
///     #[disk_value(rename = "00aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V0,
///     #[disk_value(rename = "01aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V1,
///     #[disk_value(rename = "02aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V2,
///     #[disk_value(rename = "03aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V3,
///     #[disk_value(rename = "04aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V4,
///     #[disk_value(rename = "05aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V5,
///     #[disk_value(rename = "06aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V6,
///     #[disk_value(rename = "07aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V7,
///     #[disk_value(rename = "08aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V8,
///     #[disk_value(rename = "09aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V9,
///     #[disk_value(rename = "10aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V10,
///     #[disk_value(rename = "11aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V11,
///     #[disk_value(rename = "12aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V12,
///     #[disk_value(rename = "13aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V13,
///     #[disk_value(rename = "14aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V14,
///     #[disk_value(rename = "15aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V15,
///     #[disk_value(rename = "16aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V16,
/// }
/// ```
///
/// 16 個（4080 バイト）なら通る:
/// ```
/// #[derive(Clone, spatial_id::collection::DiskValue)]
/// enum Risk {
///     #[disk_value(rename = "00aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V0,
///     #[disk_value(rename = "01aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V1,
///     #[disk_value(rename = "02aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V2,
///     #[disk_value(rename = "03aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V3,
///     #[disk_value(rename = "04aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V4,
///     #[disk_value(rename = "05aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V5,
///     #[disk_value(rename = "06aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V6,
///     #[disk_value(rename = "07aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V7,
///     #[disk_value(rename = "08aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V8,
///     #[disk_value(rename = "09aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V9,
///     #[disk_value(rename = "10aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V10,
///     #[disk_value(rename = "11aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V11,
///     #[disk_value(rename = "12aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V12,
///     #[disk_value(rename = "13aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V13,
///     #[disk_value(rename = "14aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V14,
///     #[disk_value(rename = "15aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
///     V15,
/// }
/// ```
#[cfg(doctest)]
struct CompileFail;

#[cfg(test)]
mod tests {
    use super::*;
    use quote::format_ident;

    fn parse_enum(variants: Vec<TokenStream2>) -> syn::Result<DiskEnum> {
        let input: DeriveInput = syn::parse2(quote! {
            enum Sample { #(#variants,)* }
        })
        .unwrap();
        DiskEnum::try_from(input)
    }

    #[test]
    fn variant_count_boundaries() {
        assert!(parse_enum(vec![]).is_err());

        let make = |n| {
            (0..n)
                .map(|i| {
                    let ident = format_ident!("V{i}");
                    quote!(#ident)
                })
                .collect()
        };
        assert!(parse_enum(make(256)).is_ok());
        assert!(parse_enum(make(257)).is_err());
    }

    #[test]
    fn variant_name_length_boundaries() {
        let ok = "a".repeat(255);
        let ng = "a".repeat(256);
        assert!(
            parse_enum(vec![quote!(
                #[disk_value(rename = #ok)]
                A
            )])
            .is_ok()
        );
        assert!(
            parse_enum(vec![quote!(
                #[disk_value(rename = #ng)]
                A
            )])
            .is_err()
        );
    }
}
