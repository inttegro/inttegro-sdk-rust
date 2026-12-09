//! Public refund or payout allocation details.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AllocationUse {
    pub id: String,
    pub amount: super::Amount,
}
