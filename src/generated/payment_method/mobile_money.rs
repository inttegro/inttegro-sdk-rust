//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MobileMoney {
    pub account_number: String,
    pub last4: String,
    pub network: crate::wallet::MobileMoneyNetwork,
}
