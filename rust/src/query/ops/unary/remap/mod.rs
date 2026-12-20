pub(crate) mod query;

#[cfg(test)]
mod test;

use crate::query::{QueryIter, SafeValue, UnaryOperator};
use crate::{Error, RangeId};
use alloc::vec::Vec;
use core::hash::Hash;
use hashbrown::HashMap;

/// 対応表に従って値を変換し、表にない値は既定値へ変換する単項演算子。
pub(crate) struct Remap<V, W> {
    table: HashMap<V, W>,
    default: W,
}

impl<V, W> Remap<V, W> {
    pub(crate) fn new(table: HashMap<V, W>, default: W) -> Self {
        Self { table, default }
    }
}

impl<V: SafeValue + Eq + Hash + 'static, W: SafeValue + 'static> UnaryOperator<V, W>
    for Remap<V, W>
{
    fn validate(&self) -> Result<(), Error> {
        Ok(())
    }

    fn run<'a>(&'a self, input: QueryIter<'a, V>) -> Result<QueryIter<'a, W>, Error> {
        Ok(QueryIter::new(input.map(|item| {
            item.map(|(id, v)| {
                let mapped = self.table.get(&v).unwrap_or(&self.default).clone();
                (id, mapped)
            })
        })))
    }

    fn reverse_target(&self, output_target: RangeId, out: &mut Vec<RangeId>) {
        out.push(output_target);
    }

    fn input_bounds(&self, bounds: Vec<RangeId>) -> Vec<RangeId> {
        bounds
    }
}
