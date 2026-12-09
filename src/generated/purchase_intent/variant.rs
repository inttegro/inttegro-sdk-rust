//! Generated, typed Inttegro domain or request value. Do not edit manually.

use crate::VariantValues;
use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Variant {
    pub active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<super::Price>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product: Option<super::Product>,
    pub product_id: String,
    pub variant_values: VariantValues,
}
