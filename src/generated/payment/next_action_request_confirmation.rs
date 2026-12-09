//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NextActionRequestConfirmation {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_request: Option<super::NextActionConfirmPaymentRequest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<crate::Timestamp>,
}
