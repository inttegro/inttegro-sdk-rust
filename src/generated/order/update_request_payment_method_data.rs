//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdateRequestPaymentMethodData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobile_money: Option<super::UpdateRequestPaymentMethodDataMobileMoney>,
    #[serde(rename = "type")]
    pub r#type: crate::payment_method::Type,
}
