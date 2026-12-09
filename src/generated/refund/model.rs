//! Generated, typed Inttegro domain or request value. Do not edit manually.

use crate::CustomData;
use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Refund {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canceled_at: Option<crate::Timestamp>,
    pub created_at: crate::Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_at: Option<crate::Timestamp>,
    pub id: String,
    pub line_items: Vec<super::LineItem>,
    pub order_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub processing_at: Option<crate::Timestamp>,
    pub reason: super::Reason,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_details: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    pub settlement: super::Settlement,
    pub status: super::Status,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub succeeded_at: Option<crate::Timestamp>,
    pub total: crate::money::Amount,
}
