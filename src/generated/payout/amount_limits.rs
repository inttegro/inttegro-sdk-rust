//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Inclusive payout amount range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmountLimits {
    pub min: super::LimitValue,
    pub max: super::LimitValue,
}
