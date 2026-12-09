//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdateRequestPaymentMethodDataMobileMoney {
    pub network: crate::wallet::MobileMoneyNetwork,
    pub account_number: String,
}
