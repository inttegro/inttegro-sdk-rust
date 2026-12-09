//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingsLookupSchedule {
    pub aging_spec: super::SettingsLookupScheduleAgingSpec,
    pub description: String,
    pub interval: String,
    pub name: String,
    pub schedule_on: String,
    #[serde(rename = "type")]
    pub r#type: String,
}
