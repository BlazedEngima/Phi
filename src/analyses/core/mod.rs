//! The generic dataflow framework.
//!
//! - [`DataFlowDomain`]: the lattice element and its `merge` operator.
//! - [`DataFlowAnalysisTrait`]: initial and boundary facts, and the block transfer function.
//! - [`DataFlowDirection`]: [`Forward`] and [`Backward`] edge handling.
//! - [`WorkList`]: the fixed-point solver.
//! - [`DataFlowResult`]: the per-block IN/OUT facts.

pub mod domain;
pub mod elements;

mod direction;
mod result;
mod traits;
mod worklist;

pub use direction::{Backward, Forward};
pub use result::DataFlowResult;
pub use traits::{
    DataFlowAnalysisTrait, DataFlowDirection, DataFlowDomain, DataFlowElement, DataFlowValue,
};
pub use worklist::WorkList;
