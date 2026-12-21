//! [`DataFlowMap`]: an insertion-ordered map for domains that attach a value
//! to each key, such as constant propagation.

use std::{
    fmt::{Debug, Display, Formatter, Result},
    ops::{Deref, DerefMut},
};

use indexmap::IndexMap;

use crate::analyses::core::{DataFlowElement, DataFlowValue};

/// Insertion-ordered storage for map-valued dataflow domains.
///
/// Ordering is retained for deterministic diagnostics and snapshot output; it
/// does not affect the semantics of a domain's lattice operations. Individual
/// analyses define what an absent key means (e.g. for constant propagation, it is
/// `Undefined`).
#[derive(Clone, PartialEq, Eq, Default)]
pub struct DataFlowMap<K: DataFlowElement, V: DataFlowValue>(pub IndexMap<K, V>);

impl<K: DataFlowElement, V: DataFlowValue> Deref for DataFlowMap<K, V> {
    type Target = IndexMap<K, V>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<K: DataFlowElement, V: DataFlowValue> DerefMut for DataFlowMap<K, V> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<K: DataFlowElement, V: DataFlowValue> Display for DataFlowMap<K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        if self.0.is_empty() {
            return write!(f, "∅");
        }

        for (i, (key, value)) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }

            write!(f, "{key}: {value}")?;
        }

        Ok(())
    }
}

impl<K: DataFlowElement, V: DataFlowValue> Debug for DataFlowMap<K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        if self.0.is_empty() {
            return write!(f, "∅");
        }

        for (i, (key, value)) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }

            write!(f, "{key:?}: {value:?}")?;
        }

        Ok(())
    }
}
