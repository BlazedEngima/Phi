use std::fmt::{self, Display, Formatter};

use crate::ir::{BlockId, Graph};

pub(super) struct BlockSetsDisplay<'a, G, F> {
    pub graph: &'a G,
    pub blocks: &'a [BlockId],
    pub field: &'static str,
    pub get_members: F,
}

impl<G, F> Display for BlockSetsDisplay<'_, G, F>
where
    G: Graph,
    F: Fn(BlockId) -> Vec<BlockId>,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for &block in self.blocks {
            let mut names: Vec<String> = (self.get_members)(block)
                .into_iter()
                .map(|member| self.graph.name(member))
                .collect();

            names.sort_unstable();

            writeln!(f, "{}:", self.graph.name(block))?;

            if names.is_empty() {
                writeln!(f, "  {}: ∅", self.field)?;
            } else {
                writeln!(f, "  {}: {}", self.field, names.join(", "))?;
            }
        }

        Ok(())
    }
}
