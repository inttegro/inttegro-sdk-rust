//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Platform limits applied to payouts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingsLimits {
    pub amount: super::AmountLimitsByCurrency,
}
