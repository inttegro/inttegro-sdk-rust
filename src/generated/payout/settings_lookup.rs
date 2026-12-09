//! Generated, typed Inttegro domain or request value. Do not edit manually.

use crate::PayoutDestinations;
use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingsLookup {
    pub destinations: PayoutDestinations,
    pub limits: super::SettingsLimits,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fx_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<super::SettingsLookupSchedule>,
}
