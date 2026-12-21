//! [`ConstantState`]: the three-level constant propagation lattice
//! (`Undefined`, `Constant`, `Overdefined`).

use std::fmt::{Debug, Display, Formatter, Result};

use crate::{analyses::core::DataFlowValue, common::types::ConstantValue};

/// Flat constant lattice. `Undefined` means no information has reached this
/// point yet (the optimistic start value), `Constant` a single known value,
/// and `Overdefined` conflicting or unknowable values.
#[derive(Debug, Default, Clone, Hash, PartialEq, Eq)]
pub enum ConstantState {
    #[default]
    Undefined,
    Constant(ConstantValue),
    Overdefined,
}

impl Display for ConstantState {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            // Both render as `?`; the snapshots do not distinguish them.
            Self::Undefined | Self::Overdefined => write!(f, "?"),
            Self::Constant(v) => write!(f, "{v}"),
        }
    }
}

impl DataFlowValue for ConstantState {}

impl ConstantState {
    /// Lattice join: `Undefined` is the identity, and two different constants
    /// collapse to `Overdefined`.
    #[must_use]
    pub fn merge(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::Undefined, Self::Undefined) => Self::Undefined,
            (Self::Undefined, other) | (other, Self::Undefined) => other.clone(),
            (Self::Constant(a), Self::Constant(b)) if a == b => Self::Constant(a.clone()),

            _ => Self::Overdefined,
        }
    }
}
