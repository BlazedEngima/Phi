//! Local value numbering: redundancy elimination, copy propagation and
//! constant folding within a single basic block.

mod core;
mod table;
mod value_num;

pub use core::LocalValueNumbering;
pub use table::LVNTable;
pub use value_num::ValueNumber;

use crate::common::types::Expression;

pub type LVNExpression = Expression<ValueNumber>;
