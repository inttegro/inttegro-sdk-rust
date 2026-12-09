//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Application {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub created_at: crate::Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<crate::Timestamp>,
    pub capabilities: super::CapabilityProjection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub children_policy: Option<crate::children_policy::ChildrenPolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret_key: Option<super::SecretKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relationship: Option<super::Relationship>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operating_policy: Option<crate::operating_policy::ApplicationPolicy>,
}
