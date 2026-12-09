//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentDeliveryResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<super::DocumentDelivery>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<crate::shared::Error>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<super::Order>,
}
