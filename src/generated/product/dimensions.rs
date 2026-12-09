//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dimensions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physical: Option<super::DimensionsPhysical>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digital: Option<super::DimensionsDigital>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom: Option<super::DimensionsCustom>,
}
