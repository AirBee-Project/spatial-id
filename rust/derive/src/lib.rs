#![doc = include_str!("../README.md")]

use heck::{
    ToKebabCase, ToLowerCamelCase, ToShoutyKebabCase, ToShoutySnakeCase, ToSnakeCase,
    ToUpperCamelCase,
};
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::{Data, DeriveInput, Error, Fields, Ident, LitStr, parse_macro_input};

/// 列挙型に `DiskValue` を実装する。フィールドを持たないバリアントだけの、ジェネリクスのない列挙型に使える。
///
/// バリアントの名前の一覧をファイルに記録し、値はバリアントの番号で書く。
/// 名前は、既定では識別子のまま（`Low` なら `"Low"`）にする。次の属性で変えられる。
///
/// - 列挙型に `#[disk_value(rename_all = "...")]`: すべての名前の書き方を変える。
///   `lowercase`、`UPPERCASE`、`PascalCase`、`camelCase`、`snake_case`、`SCREAMING_SNAKE_CASE`、
///   `kebab-case`、`SCREAMING-KEBAB-CASE` から選ぶ。
/// - バリアントに `#[disk_value(rename = "...")]`: そのバリアントの名前を指定する。`rename_all` より優先する。
///
/// 名前が重複するか、255 バイトを超えるか、バリアントが 256 個を超えるとコンパイルエラーになる。
/// ファイルを作ったあとにバリアントの並びや名前を変えると、そのファイルは開けなくなる。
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
                    rename_all = Some(RenameAll::try_from(&meta.value()?.parse::<LitStr>()?)?);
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
                        rename = Some(meta.value()?.parse::<LitStr>()?.value());
                        Ok(())
                    } else {
                        Err(meta.error("expected `rename`"))
                    }
                })?;
            }
            let ident = variant.ident.to_string();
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

impl TryFrom<&LitStr> for RenameAll {
    type Error = Error;

    fn try_from(lit: &LitStr) -> syn::Result<Self> {
        Ok(match lit.value().as_str() {
            "lowercase" => RenameAll::Lower,
            "UPPERCASE" => RenameAll::Upper,
            "PascalCase" => RenameAll::Pascal,
            "camelCase" => RenameAll::Camel,
            "snake_case" => RenameAll::Snake,
            "SCREAMING_SNAKE_CASE" => RenameAll::ScreamingSnake,
            "kebab-case" => RenameAll::Kebab,
            "SCREAMING-KEBAB-CASE" => RenameAll::ScreamingKebab,
            _ => {
                return Err(Error::new_spanned(
                    lit,
                    "unknown rename_all; expected one of `lowercase`, `UPPERCASE`, `PascalCase`, \
                     `camelCase`, `snake_case`, `SCREAMING_SNAKE_CASE`, `kebab-case`, `SCREAMING-KEBAB-CASE`",
                ));
            }
        })
    }
}
