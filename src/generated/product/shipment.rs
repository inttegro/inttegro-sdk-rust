//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shipment {
    #[serde(rename = "type")]
    pub r#type: super::ShipmentType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<super::Delivery>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download: Option<super::Download>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render: Option<super::Render>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<super::Service>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<super::Stream>,
}
