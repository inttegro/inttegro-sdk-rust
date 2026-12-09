//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateRequestRelationshipPolicy {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub child_standing: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub management: Option<super::ManagementRole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credentials: Option<super::CredentialOwner>,
}
