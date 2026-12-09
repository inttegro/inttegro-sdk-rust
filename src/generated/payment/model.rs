//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Payment {
    pub id: String,
    pub status: super::Status,
    pub statement_descriptor: String,
    pub amount: crate::money::Amount,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing_details: Option<super::BillingDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub balance_transaction: Option<crate::balance_transaction::BalanceTransaction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_method: Option<crate::payment_method::Snapshot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer: Option<super::Customer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt: Option<crate::order::Receipt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_attempt: Option<super::Attempt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_action: Option<super::NextAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_error: Option<super::Error>,
    pub initiated_at: crate::Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executed_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canceled_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expired_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_offline: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_method_types: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payout_configuration: Option<crate::payout::Configuration>,
}
