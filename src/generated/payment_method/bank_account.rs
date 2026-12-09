//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BankAccount {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ghana_bank_account: Option<super::BankAccountGhanaBankAccount>,
    #[serde(rename = "type")]
    pub r#type: crate::bank_account::Type,
}
