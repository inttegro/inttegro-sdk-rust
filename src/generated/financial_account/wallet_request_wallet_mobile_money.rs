//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WalletRequestWalletMobileMoney {
    pub account_number: String,
    pub network: crate::wallet::MobileMoneyNetwork,
}
