pub(crate) mod query;

#[cfg(test)]
mod test;

use crate::collection::ValueType;
use crate::query::{PlanNode, QueryIter, QueryValue, SafeValue, UnaryOperator};
use crate::{Error, RangeId};
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::hash::Hash;
use hashbrown::HashMap;

struct RemapPlan {
    output_type: ValueType,
    table: Vec<(QueryValue, QueryValue)>,
    default: QueryValue,
}

/// 対応表に従って値を変換し、表にない値は既定値へ変換する単項演算子。
pub(crate) struct Remap<V, W> {
    table: HashMap<V, W>,
    default: W,
    plan: Option<RemapPlan>,
}

impl<V, W> Remap<V, W> {
    pub(crate) fn new(table: HashMap<V, W>, default: W) -> Self {
        Self {
            table,
            default,
            plan: None,
        }
    }

    pub(crate) fn with_plan(
        table: HashMap<V, W>,
        default: W,
        output_type: ValueType,
        plan_table: Vec<(QueryValue, QueryValue)>,
        plan_default: QueryValue,
    ) -> Self {
        Self {
            table,
            default,
            plan: Some(RemapPlan {
                output_type,
                table: plan_table,
                default: plan_default,
            }),
        }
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

    fn to_plan_node(&self, input: PlanNode) -> Option<PlanNode> {
        let plan = self.plan.as_ref()?;
        Some(PlanNode::RemapOr {
            output_type: Some(plan.output_type.clone()),
            table: plan.table.clone(),
            default: plan.default.clone(),
            input: Box::new(input),
        })
    }
}
