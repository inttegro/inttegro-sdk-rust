//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PurchaseIntent {
    pub allow_variants: bool,
    pub created_at: crate::Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<crate::Timestamp>,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inactive_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merchant: Option<super::Merchant>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<super::Price>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presentation: Option<super::Presentation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product: Option<super::Product>,
    pub quantity: super::Quantity,
    pub status: super::Status,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<crate::Timestamp>,
    pub usage: super::Usage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_set: Option<super::VariantSet>,
}
