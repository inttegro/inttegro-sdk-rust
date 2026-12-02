use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
/// Canonical balance-transaction aging rules accepted by the payout API.
pub enum PayoutBTAgingSpecId {
    #[serde(rename = "bt_aging_spec_immediate")]
    Immediate,
    #[serde(rename = "bt_aging_spec_24_hourly")]
    Hourly24,
    #[serde(rename = "bt_aging_spec_48_hourly")]
    Hourly48,
    #[serde(rename = "bt_aging_spec_168_hourly")]
    Hourly168,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Selects one canonical payout aging rule.
pub struct PayoutBTAgingSpecSelection {
    /// Stable public identifier for the rule to apply.
    pub id: PayoutBTAgingSpecId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Request for changing payout balance-transaction aging.
pub struct SetPayoutBTAgingSpecRequest {
    /// Rule to use for future payout eligibility checks.
    pub bt_aging_spec: PayoutBTAgingSpecSelection,
}
