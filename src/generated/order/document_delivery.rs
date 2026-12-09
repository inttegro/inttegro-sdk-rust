//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentDelivery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deliveries: Option<Vec<super::DocumentDeliveryAttempt>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_kind: Option<super::DocumentKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_channels: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failures: Option<Vec<super::DocumentDeliveryFailure>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_channels: Option<Vec<String>>,
}
