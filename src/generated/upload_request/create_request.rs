//! Generated, typed Inttegro domain or request value. Do not edit manually.

use crate::CustomData;
use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constraints: Option<super::ConstraintsInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<super::DisplayInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<crate::file::PartyInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient: Option<crate::file::PartyInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<crate::file::ResourceInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requester: Option<crate::file::ActorInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attempts: Option<super::AttemptsRequest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<crate::Timestamp>,
    pub purpose: String,
}
