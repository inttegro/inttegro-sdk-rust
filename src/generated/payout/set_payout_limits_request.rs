use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Inclusive GHS payout range expressed in pesewas.
pub struct AmountRangeInput {
    /// Smallest permitted payout amount. Must not exceed [`Self::max`].
    pub min: i64,
    /// Largest permitted payout amount.
    pub max: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Currency-specific ranges accepted by the payout limits operation.
pub struct AmountLimitsInput {
    /// Inclusive range for Ghana cedi payouts.
    pub ghs: AmountRangeInput,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Typed payout limits to update.
pub struct LimitsInput {
    /// Inclusive amount ranges keyed by supported currency.
    pub amount: AmountLimitsInput,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Request for updating the application's payout amount limits.
pub struct SetLimitsRequest {
    /// Payout limit values to apply.
    pub limits: LimitsInput,
}
