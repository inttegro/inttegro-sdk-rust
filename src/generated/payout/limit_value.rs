use serde::{Deserialize, Serialize};

/// A payout limit expressed in the currency's smallest unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LimitValue {
    pub value: i64,
}
