use serde::{Deserialize, Serialize};

/// A payout limit expressed in the currency's smallest unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PayoutLimitValue {
    pub value: i64,
}
