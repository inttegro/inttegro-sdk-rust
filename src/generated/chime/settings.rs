//! Effective, non-secret Chime delivery settings.

use serde::{Deserialize, Serialize};

/// Typed SMS and email settings used by Chimes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub sms: super::SmsSettings,
    pub email: super::EmailSettings,
}
