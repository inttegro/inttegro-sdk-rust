//! Generated, typed Inttegro domain or request value. Do not edit manually.

use crate::JsonData;
use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmailSchemaMarkup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<super::EmailSchemaKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub json_ld: Option<JsonData>,
}
