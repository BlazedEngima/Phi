//! The domain type and its merge operator for this analysis.

use std::fmt::{Debug, Display, Formatter, Result};

use crate::analyses::core::{DataFlowDomain, domain::DataFlowSet, elements::SymbolicExpression};

#[repr(transparent)]
#[derive(Default, Debug, Clone, Eq, PartialEq)]
pub struct AvailableExpressions {
    pub expressions: DataFlowSet<SymbolicExpression>,
}

impl DataFlowDomain for AvailableExpressions {
    /// Must-analysis join: retain only expressions present on both paths.
    /// The solver initializes non-boundary blocks to the universe so repeated
    /// intersections monotonically remove expressions until the fixed point.
    fn merge(&mut self, other: &Self) {
        self.expressions
            .retain(|expr| other.expressions.contains(expr));
    }
}

impl Display for AvailableExpressions {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.expressions)
    }
}
