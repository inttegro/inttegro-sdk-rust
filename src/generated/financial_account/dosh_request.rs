//! Generated, typed Inttegro domain or request value. Do not edit manually.

use crate::{CustomDataInput, DoshAccount};
use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DoshRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomDataInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull_configuration: Option<super::DoshRequestPullConfiguration>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_configuration: Option<super::DoshRequestPushConfiguration>,
    pub currency: String,
    pub label: String,
    pub owner: super::OwnerInput,
    pub reference: String,
    #[serde(rename = "type")]
    pub r#type: super::Type,
    pub dosh_account: DoshAccount,
}
