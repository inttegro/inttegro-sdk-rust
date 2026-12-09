//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Request {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_meta: Option<super::RequestRequestMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_template: Option<super::RequestMessageTemplate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<crate::chime::EmailMessageInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender: Option<String>,
    pub recipients: Vec<serde_json::Value>,
}
