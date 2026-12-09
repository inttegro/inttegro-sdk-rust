//! Generated, typed Inttegro domain or request value. Do not edit manually.

use crate::{CustomData, FileMetadata};
use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UploadRequest {
    pub id: String,
    pub purpose: String,
    pub status: super::Status,
    pub active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload_url: Option<String>,
    pub constraints: super::Constraints,
    pub display: super::Display,
    pub subject: crate::file::Party,
    pub recipient: crate::file::Party,
    pub resource: crate::file::Resource,
    pub requester: super::Actor,
    pub attempts: super::Attempts,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_error: Option<super::LatestError>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canceled_by: Option<super::Actor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<FileMetadata>,
    pub created_at: crate::Timestamp,
    pub updated_at: crate::Timestamp,
    pub expires_at: crate::Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uploading_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fulfilled_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expired_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canceled_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attempt: Option<super::Attempt>,
}
