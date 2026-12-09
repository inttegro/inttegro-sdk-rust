//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineItem {
    pub id: String,
    #[deprecated(note = "use order_line_item.id")]
    pub order_line_item_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_line_item: Option<super::OrderLineItem>,
    pub original_amount_paid: crate::money::Amount,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<super::Reason>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_details: Option<String>,
    pub refund_amount: crate::money::Amount,
}
