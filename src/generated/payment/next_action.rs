//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NextAction {
    #[serde(rename = "type")]
    pub r#type: super::NextActionType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm_payment: Option<super::NextActionConfirmPayment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect: Option<super::NextActionRedirect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorize: Option<super::NextActionAuthorize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_confirmation: Option<super::NextActionRequestConfirmation>,
}
