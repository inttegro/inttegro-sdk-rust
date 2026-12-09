//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Hosted document formats for a payment receipt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReceiptFormat {
    pub web: super::DocumentFormat,
    pub pdf: super::DocumentFormat,
}

/// Receipt issued for a paid order payment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Receipt {
    pub format: ReceiptFormat,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_summary: Option<super::DocumentDeliverySummary>,
}
