//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// A sparse view of one balance transaction's contribution to a payout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BalanceTransaction {
    /// The exact portion allocated to this payout.
    pub allocated_amount: crate::money::Amount,
    /// The balance transaction's original amount before allocations.
    pub amount: crate::money::Amount,
    /// Unique balance transaction identifier.
    pub id: String,
    /// Whether this contribution remains reserved, completed, or released.
    pub status: super::BalanceTransactionStatus,
}
