//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurrencyBalanceSnapshot {
    pub available: super::Value,
    pub includes_transactions_before: crate::Timestamp,
    pub pending: super::Value,
    pub refund: super::CurrencyBalanceSnapshotRefund,
    pub reserved: super::CurrencyBalanceSnapshotReserved,
}
