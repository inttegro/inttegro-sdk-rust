//! Generated, typed Inttegro domain or request value. Do not edit manually.

use crate::MessageHeaders;
use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmailContentInput {
    #[serde(rename = "from")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_: Option<super::MailboxInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<super::MailboxInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<MessageHeaders>,
    pub subject: String,
    pub html: String,
}
