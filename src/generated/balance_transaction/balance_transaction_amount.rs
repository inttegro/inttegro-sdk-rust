//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BalanceTransactionAmount {
    /// Payment-only available partition in minor units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available: Option<i64>,
    pub currency: String,
    /// Payment-only pending partition in minor units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<i64>,
    /// Payment-only spent partition. Some responses deliberately carry zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spent: Option<i64>,
    pub value: i64,
}
