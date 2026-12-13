use crate::codec::{Encode, decode_flex, decode_intervals};
use js_sys::{Array, Float64Array, Uint32Array};
use spatial_id::collection::SpatialIdIter;
use wasm_bindgen::prelude::*;

/// FlexId の数値列を、時間方向に隣り合う同じ値の要素ごとに結合する。
///
/// JS の値は Wasm で比べられないので、`keys` に値を見分ける番号を渡し、同じ番号の要素だけを結合する。省くと全て同じ値として扱う。
/// `intervals` は単位の候補の秒数で、省くと結合した区間を表せる最も粗い単位にする。
/// `single` なら、返す要素のうち最も高いズームレベルにそろえた SingleId に展開する。
///
/// `[RangeId（single なら SingleId）の数値列, 各要素の番号]` を返す。
#[wasm_bindgen(js_name = timeMerge, unchecked_return_type = "[Float64Array, Uint32Array]")]
pub fn time_merge(
    ids: &[f64],
    keys: Option<Vec<u32>>,
    intervals: Option<Vec<f64>>,
    single: bool,
) -> Result<Array, JsError> {
    let keys = keys.unwrap_or_else(|| vec![0; ids.len() / 8]);
    let rows = ids
        .chunks(8)
        .zip(keys)
        .map(|(id, key)| Ok((decode_flex(id)?, key)))
        .collect::<Result<Vec<_>, JsError>>()?;
    let mut merged = SpatialIdIter::new(rows.into_iter());
    if let Some(units) = decode_intervals(intervals)? {
        merged = merged.time_relabel(&units);
    }
    let (mut out, mut out_keys) = (Vec::new(), Vec::new());
    if single {
        for (id, key) in merged.single_ids() {
            id.encode(&mut out);
            out_keys.push(key);
        }
    } else {
        for (id, key) in merged {
            id.encode(&mut out);
            out_keys.push(key);
        }
    }
    Ok(Array::of2(
        &Float64Array::from(out.as_slice()),
        &Uint32Array::from(out_keys.as_slice()),
    ))
}
