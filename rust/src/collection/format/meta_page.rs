use super::{Page, PageId, ValueCodec, ValueType};
use crate::StorageError;
use alloc::{boxed::Box, string::String, vec::Vec};
use zerocopy::byteorder::{BigEndian, U16, U64};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

/// コミットのたびに書く、ルートの位置を残すページ。
/// ファイル先頭の 2 ページに世代の偶奇で交互に書く。書いている途中で落ちてもチェックサムが合わなくなるだけで、
/// もう一方に直前のコミットが残る。
#[derive(Clone, FromBytes, IntoBytes, Immutable, KnownLayout)]
#[repr(C)]
pub(crate) struct MetaPage {
    /// disk 形式のファイルであることを示す [`MAGIC`](Self::MAGIC)。
    magic: [u8; 4],
    /// ファイル形式の [`VERSION`](Self::VERSION)。
    version: U16<BigEndian>,
    generation: U64<BigEndian>,
    /// [`FlexId::ROOTS`](crate::FlexId::ROOTS) の各領域のルートのページ番号。0 はメタページの位置でルートには使われないので、ルートがないことを表す。
    roots: [U64<BigEndian>; 2],
    /// ファイルを作ったときの [`ValueType`] の番号。列挙型のバリアントの名前は [`VariantsPage`] に置く。
    value_type: u8,
}

impl MetaPage {
    /// メタページを置く 2 ページ。
    pub(crate) const PAGE_IDS: [PageId; 2] = [PageId(0), PageId(1)];

    const MAGIC: [u8; 4] = *b"SPID";

    /// 形式を変えたら上げる。違うバージョンのファイルは開かない。
    const VERSION: u16 = 2;

    pub(crate) fn new(generation: u64, roots: [Option<PageId>; 2], value_type: &ValueType) -> Self {
        MetaPage {
            magic: Self::MAGIC,
            version: U16::new(Self::VERSION),
            generation: U64::new(generation),
            roots: roots.map(|root| U64::new(root.map_or(0, |page_id| page_id.0))),
            value_type: value_type.code(),
        }
    }

    /// 読み出したメタページ `pages` のうち、チェックサムが合い世代が最も大きいもの。
    ///
    /// どれもチェックサムが合わなければ [`None`]。disk 形式のファイルでなければ [`StorageError::Corrupt`]、
    /// 形式のバージョンが違えば [`StorageError::Incompatible`] を返す。
    pub(crate) fn latest(pages: &[Box<Page>]) -> Result<Option<&Self>, StorageError> {
        let Some(latest) = pages
            .iter()
            .filter_map(|page| page.try_head_as::<Self>().ok())
            .max_by_key(|meta| meta.generation())
        else {
            return Ok(None);
        };
        if latest.magic != Self::MAGIC {
            return Err(StorageError::Corrupt);
        }
        if latest.version.get() != Self::VERSION {
            return Err(StorageError::Incompatible);
        }
        Ok(Some(latest))
    }

    /// 先頭のヘッダページ群から最新のメタページと [`ValueCodec`] を返す。
    ///
    /// 有効なメタページがなければ [`None`] を返す。
    pub(crate) fn read_header<'a>(
        header: &'a [Box<Page>],
        expected: Option<&ValueType>,
    ) -> Result<Option<(&'a Self, ValueCodec)>, StorageError> {
        let meta_pages = &header[..header.len().min(Self::PAGE_IDS.len())];
        let Some(meta) = Self::latest(meta_pages)? else {
            return Ok(None);
        };
        let variants = header
            .get(VariantsPage::PAGE_ID.0 as usize)
            .ok_or(StorageError::Corrupt)?;
        Ok(Some((
            meta,
            ValueCodec::new(meta.value_type(variants)?, expected)?,
        )))
    }

    /// ファイルを作ったときの値の型。列挙型のバリアントの名前は `variants` から読む。
    pub(crate) fn value_type(&self, variants: &Page) -> Result<ValueType, StorageError> {
        let names = variants.try_head_as::<VariantsPage>()?.names()?;
        ValueType::from_code(self.value_type, names)
            .filter(ValueType::is_recordable)
            .ok_or(StorageError::Corrupt)
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation.get()
    }

    /// 書き込む先のページと、書き込むページ。世代の偶奇で 2 つのメタページを交互に使う。
    pub(crate) fn encode(&self) -> (PageId, Box<Page>) {
        let page_id = Self::PAGE_IDS[(self.generation() % 2) as usize];
        (page_id, Page::of(self))
    }

    /// 各領域のルートのページ。ルートがなければ [`None`]。Node を置けないページを指していれば [`StorageError::Corrupt`] を返す。
    pub(crate) fn roots(&self) -> Result<[Option<PageId>; 2], StorageError> {
        let [upper, lower] = self.roots.map(|root| match PageId(root.get()) {
            PageId(0) => Ok(None),
            page_id => page_id.node_page().map(Some),
        });
        Ok([upper?, lower?])
    }
}

/// ファイルを作るときに 1 回だけ書く、列挙型のバリアントの名前の一覧。メタページの直後に置く。
///
/// バリアントはファイルを作ったあとに変えないので、コミットのたびに書くメタページとは分け、1 つだけ持つ。
/// 列挙型でない値の型でも、空の一覧として書く。
#[derive(FromBytes, IntoBytes, Immutable, KnownLayout)]
#[repr(C)]
pub(crate) struct VariantsPage {
    /// バリアントの数。
    count: U16<BigEndian>,
    /// バリアントの名前を、番号の順に「長さ 1 バイト + UTF-8」で並べる。残りは 0 で埋める。
    names: [u8; VariantsPage::NAMES_LEN],
}

impl VariantsPage {
    pub(crate) const PAGE_ID: PageId = PageId(2);

    /// バリアントの名前を並べる欄のバイト長。
    const NAMES_LEN: usize = Page::CAPACITY - size_of::<U16<BigEndian>>();
}

// spatial-id-derive の DiskEnum::MAX_VARIANTS_LEN と一致させる
const _: () = assert!(VariantsPage::NAMES_LEN == 4090);

impl VariantsPage {
    /// 値の型 `value_type` のバリアントの一覧を書いたページ。記録できなければ [`StorageError::Incompatible`] を返す。
    pub(crate) fn encode(value_type: &ValueType) -> Result<Box<Page>, StorageError> {
        if !value_type.is_recordable() {
            return Err(StorageError::Incompatible);
        }
        let names: &[String] = match value_type {
            ValueType::Enum(names) => names,
            _ => &[],
        };
        let mut page = VariantsPage {
            count: U16::new(names.len() as u16),
            names: [0; Self::NAMES_LEN],
        };
        let mut rest = &mut page.names[..];
        for name in names {
            let (head, tail) = rest.split_at_mut(1 + name.len());
            head[0] = name.len() as u8;
            head[1..].copy_from_slice(name.as_bytes());
            rest = tail;
        }
        Ok(Page::of(&page))
    }

    fn names(&self) -> Result<Vec<String>, StorageError> {
        let count = usize::from(self.count.get());
        if count > 1 << u8::BITS {
            return Err(StorageError::Corrupt);
        }
        let mut rest = &self.names[..];
        let mut names = Vec::with_capacity(count);
        for _ in 0..count {
            let (&len, tail) = rest.split_first().ok_or(StorageError::Corrupt)?;
            let (name, tail) = tail
                .split_at_checked(usize::from(len))
                .ok_or(StorageError::Corrupt)?;
            let name = core::str::from_utf8(name).map_err(|_| StorageError::Corrupt)?;
            names.push(name.into());
            rest = tail;
        }
        Ok(names)
    }
}

impl PageId {
    /// Node を置く最初のページ。前のページはメタページと [`VariantsPage`]。
    pub(crate) const FIRST_NODE: PageId = PageId(3);

    /// Node を置けるページなら自身を返す。メタページか [`VariantsPage`] なら [`StorageError::Corrupt`] を返す。
    pub(crate) fn node_page(self) -> Result<Self, StorageError> {
        if self.0 < Self::FIRST_NODE.0 {
            Err(StorageError::Corrupt)
        } else {
            Ok(self)
        }
    }
}

impl ValueType {
    /// ファイルに記録できるか。列挙型なら、バリアントが 1〜256 個で、名前が重複せず、
    /// どの名前も 255 バイト以下で、名前を並べた欄が [`VariantsPage::NAMES_LEN`] に収まる。
    pub(crate) fn is_recordable(&self) -> bool {
        let ValueType::Enum(names) = self else {
            return true;
        };
        // 名前で値を返す言語では、重複した名前のバリアントを区別できない
        let duplicated = names
            .iter()
            .enumerate()
            .any(|(i, name)| names[..i].contains(name));
        !names.is_empty()
            && names.len() <= 1 << u8::BITS
            && !duplicated
            && names.iter().all(|name| name.len() <= usize::from(u8::MAX))
            && names.iter().map(|name| 1 + name.len()).sum::<usize>() <= VariantsPage::NAMES_LEN
    }

    /// メタページに書く番号。
    fn code(&self) -> u8 {
        match self {
            ValueType::Empty => 0,
            ValueType::Boolean => 1,
            ValueType::Uint8 => 2,
            ValueType::Uint16 => 3,
            ValueType::Uint32 => 4,
            ValueType::Uint64 => 5,
            ValueType::Int8 => 6,
            ValueType::Int16 => 7,
            ValueType::Int32 => 8,
            ValueType::Int64 => 9,
            ValueType::String => 10,
            ValueType::Enum(_) => 11,
        }
    }

    /// [`code`](Self::code) の逆。列挙型でないのにバリアントがあるか、知らない番号なら [`None`]。
    fn from_code(code: u8, variants: Vec<String>) -> Option<Self> {
        let value_type = match code {
            0 => ValueType::Empty,
            1 => ValueType::Boolean,
            2 => ValueType::Uint8,
            3 => ValueType::Uint16,
            4 => ValueType::Uint32,
            5 => ValueType::Uint64,
            6 => ValueType::Int8,
            7 => ValueType::Int16,
            8 => ValueType::Int32,
            9 => ValueType::Int64,
            10 => ValueType::String,
            11 => return Some(ValueType::Enum(variants)),
            _ => return None,
        };
        variants.is_empty().then_some(value_type)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::{format, string::ToString, vec};

    /// 列挙型は、バリアントの数、名前の重複と長さ、名前を並べた欄の長さが収まるときだけ記録できる。
    #[test]
    fn is_recordable_checks_variant_limits() {
        let names = |count: usize, len: usize| -> ValueType {
            ValueType::Enum((0..count).map(|i| format!("{i:0len$}")).collect())
        };
        assert!(ValueType::Uint8.is_recordable());
        assert!(!ValueType::Enum(vec![]).is_recordable());
        assert!(names(256, 3).is_recordable());
        assert!(!names(257, 3).is_recordable());
        assert!(names(1, 255).is_recordable());
        assert!(!names(1, 256).is_recordable());
        // 欄は 4090 バイト。1 + 15 バイトの名前 255 個は 4080 バイトで収まり、256 個は 4096 バイトで収まらない
        assert!(names(255, 15).is_recordable());
        assert!(!names(256, 15).is_recordable());
        assert!(!ValueType::Enum(vec!["a".to_string(), "a".to_string()]).is_recordable());
    }

    /// 書いた値の型をメタページと VariantsPage から読み出せ、記録できない値の型では書かない。
    #[test]
    fn value_type_roundtrip() {
        for value_type in [
            ValueType::Uint8,
            ValueType::Enum(vec!["low".to_string(), "high".to_string()]),
        ] {
            let meta = MetaPage::new(0, [None, None], &value_type);
            let variants = VariantsPage::encode(&value_type).unwrap();
            assert_eq!(meta.value_type(&variants), Ok(value_type));
        }
        assert_eq!(
            VariantsPage::encode(&ValueType::Enum(vec!["a".to_string(); 2])).err(),
            Some(StorageError::Incompatible)
        );
    }

    /// 列挙型でない値の型のメタページに、バリアントのある一覧が付いていれば壊れている。
    #[test]
    fn value_type_rejects_variants_of_other_type() {
        let meta = MetaPage::new(0, [None, None], &ValueType::Uint8);
        let variants = VariantsPage::encode(&ValueType::Enum(vec!["low".to_string()])).unwrap();
        assert_eq!(meta.value_type(&variants), Err(StorageError::Corrupt));
    }

    /// バリアント数が上限 256 を超える VariantsPage は壊れている。
    #[test]
    fn variants_page_rejects_count_over_limit() {
        let page = VariantsPage {
            count: U16::new(257),
            names: [0; VariantsPage::NAMES_LEN],
        };
        assert_eq!(page.names(), Err(StorageError::Corrupt));
    }
}
