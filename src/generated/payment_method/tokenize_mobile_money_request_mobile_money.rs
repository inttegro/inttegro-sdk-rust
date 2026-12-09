//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TokenizeMobileMoneyRequestMobileMoney {
    pub account_number: String,
    pub network: crate::wallet::MobileMoneyNetwork,
}
