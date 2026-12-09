//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DimensionsInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physical: Option<super::DimensionsInputPhysical>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digital: Option<super::DimensionsInputDigital>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom: Option<super::DimensionsInputCustom>,
}
