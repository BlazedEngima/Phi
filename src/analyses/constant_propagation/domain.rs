//! The domain type and its merge operator for this analysis.

use std::fmt::{Debug, Display, Formatter, Result};

use crate::analyses::core::{
    DataFlowDomain,
    domain::DataFlowMap,
    elements::{ConstantState, Variable},
};

#[repr(transparent)]
#[derive(Default, Debug, Clone, Eq, PartialEq)]
pub struct ConstantMap {
    pub variables: DataFlowMap<Variable, ConstantState>,
}

impl DataFlowDomain for ConstantMap {
    /// Pointwise lattice join. A missing key represents `Undefined`, the
    /// bottom element, so inserting a key present only on the other path is
    /// equivalent to joining its value with Undefined. Existing keys use the
    /// three-level `ConstantState` join to preserve equal constants and turn
    /// conflicting or unknown values into Overdefined.
    fn merge(&mut self, other: &Self) {
        for (key, value) in other.variables.iter() {
            self.variables
                .entry(key.clone())
                .and_modify(|v| *v = v.merge(value))
                .or_insert_with(|| value.clone());
        }
    }
}

impl Display for ConstantMap {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.variables)
    }
}
