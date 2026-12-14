pub(crate) mod query;

#[cfg(test)]
mod test;

use crate::Error;
use crate::query::SafeValue;
use crate::query::ops::binary::run_binary;
use crate::query::{PlanNode, QueryIter, merge_policy::MergePolicy, traits::BinaryOperator};
use alloc::boxed::Box;

/// [`MergePolicy`] で重ね合わせる二項演算子。
pub struct Merge<V, P> {
    _marker: core::marker::PhantomData<fn() -> (V, P)>,
}

impl<V, P> Merge<V, P> {
    pub fn new() -> Self {
        Self {
            _marker: core::marker::PhantomData,
        }
    }
}

impl<V, P> Default for Merge<V, P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V: SafeValue + 'static, P> BinaryOperator<V> for Merge<V, P>
where
    P: MergePolicy<V>,
{
    fn run<'a>(
        &'a self,
        lhs: QueryIter<'a, V>,
        rhs: QueryIter<'a, V>,
    ) -> Result<QueryIter<'a, V>, Error> {
        run_binary(
            lhs,
            rhs,
            Some(core::convert::identity),
            Some(core::convert::identity),
            Some(P::resolve),
        )
    }

    fn to_plan_node(&self, lhs: PlanNode, rhs: PlanNode) -> Option<PlanNode> {
        Some(PlanNode::Merge {
            policy: P::KIND,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        })
    }
}
