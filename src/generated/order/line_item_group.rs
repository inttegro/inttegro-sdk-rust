//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineItemGroup {
    pub line_items: Vec<super::LineItem>,
    pub total: crate::money::Amount,
}
