use serde::{Deserialize, Serialize};

/// Closed set of currency-specific payout limits returned by the API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmountLimitsByCurrency {
    pub ghs: super::AmountLimits,
}
