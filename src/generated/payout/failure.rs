//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Caller-safe information about a terminal payout failure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Failure {
    pub detail: String,
    pub reason: super::FailureReason,
    pub retryable: bool,
}
