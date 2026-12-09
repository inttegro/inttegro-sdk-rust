//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContentsRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disposition: Option<super::Disposition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<super::Delivery>,
    pub file_id: String,
}
