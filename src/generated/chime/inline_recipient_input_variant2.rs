//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineRecipientInputVariant2 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub email: super::InlineRecipientInputVariant2Email,
    #[serde(rename = "type")]
    pub r#type: super::RecipientType,
}
