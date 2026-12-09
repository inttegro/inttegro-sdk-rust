//! Generated, typed Inttegro domain or request value. Do not edit manually.

use crate::{CustomData, FileMetadata};
use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct File {
    pub id: String,
    pub purpose: String,
    pub status: super::Status,
    pub scan_status: super::ScanStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    pub content_type: String,
    pub size: i64,
    pub checksum_sha256: String,
    pub created_by: super::Actor,
    pub source: super::Source,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<super::Media>,
    pub storage: super::PublicFileStorage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<super::DeliveryDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_error: Option<super::LatestError>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<FileMetadata>,
    pub created_at: crate::Timestamp,
    pub updated_at: crate::Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_at: Option<crate::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<crate::Timestamp>,
}
