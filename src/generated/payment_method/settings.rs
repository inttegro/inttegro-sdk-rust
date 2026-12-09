//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobile_money: Option<super::TypeSetting>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bank_account: Option<super::TypeSetting>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<super::TypeSetting>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motito: Option<super::TypeSetting>,
}
