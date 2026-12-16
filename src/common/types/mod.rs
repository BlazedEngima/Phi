//! Small value types shared across analyses and transformations.

mod bitset;
mod constant;
mod expression;

pub use bitset::BitSet;
pub use constant::{ConstantType, ConstantValue, ExtractConstant};
pub use expression::Expression;
