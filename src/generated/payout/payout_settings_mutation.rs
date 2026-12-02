//! Generated, typed Inttegro domain or request value. Do not edit manually.

use crate::{PayoutDestinations, PayoutSettingsLimits, PayoutSettingsMutationSchedule};
use serde::{Deserialize, Serialize};

/// Effective payout settings returned after a configuration change.
///
/// The API may omit fields unrelated to the operation. `limits` is always
/// present; changing the aging rule also returns the updated `schedule`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PayoutSettingsMutation {
    /// Effective platform payout amount limits.
    pub limits: PayoutSettingsLimits,
    /// Updated currency-to-financial-account assignments, when returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destinations: Option<PayoutDestinations>,
    /// Updated foreign-exchange setting, when returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fx_enabled: Option<bool>,
    /// Payout settings identifier, when returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Updated payout schedule, when returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<PayoutSettingsMutationSchedule>,
}
