//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BankRequestBankAccount {
    #[serde(rename = "type")]
    pub r#type: crate::bank_account::Type,
    pub ghana_bank_account: super::BankRequestBankAccountGhanaBankAccount,
}
