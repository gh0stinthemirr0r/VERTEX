//! Parser trait definition

use crate::error::Result;

/// Trait for output parsers
pub trait OutputParser: Send + Sync {
    type Output;

    /// Parse raw command output
    fn parse(&self, output: &str) -> Result<Self::Output>;

    /// Get parser name
    fn name(&self) -> &str;
}
