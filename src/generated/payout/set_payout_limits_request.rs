use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Inclusive GHS payout range expressed in pesewas.
pub struct PayoutAmountRangeInput {
    /// Smallest permitted payout amount. Must not exceed [`Self::max`].
    pub min: i64,
    /// Largest permitted payout amount.
    pub max: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Currency-specific ranges accepted by the payout limits operation.
pub struct PayoutAmountLimitsInput {
    /// Inclusive range for Ghana cedi payouts.
    pub ghs: PayoutAmountRangeInput,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Typed payout limits to update.
pub struct PayoutLimitsInput {
    /// Inclusive amount ranges keyed by supported currency.
    pub amount: PayoutAmountLimitsInput,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Request for updating the application's payout amount limits.
pub struct SetPayoutLimitsRequest {
    /// Payout limit values to apply.
    pub limits: PayoutLimitsInput,
}
