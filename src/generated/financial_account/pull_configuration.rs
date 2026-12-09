//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PullConfiguration {
    pub enabled_at: crate::Timestamp,
    pub mandate: super::PullConfigurationMandate,
}
