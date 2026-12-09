//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WalletRequestWallet {
    #[serde(rename = "type")]
    pub r#type: crate::wallet::Type,
    pub mobile_money: super::WalletRequestWalletMobileMoney,
}
