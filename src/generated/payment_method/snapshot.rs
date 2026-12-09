//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bank_account: Option<super::SnapshotBankAccount>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<super::Card>,
    pub created_at: crate::Timestamp,
    pub customer_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobile_money: Option<super::SnapshotMobileMoney>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<super::SnapshotOwner>,
    #[serde(rename = "type")]
    pub r#type: super::Type,
    pub verified: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified_at: Option<crate::Timestamp>,
}
