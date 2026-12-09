//! Typed application capability states.

use serde::{Deserialize, Serialize};

/// Current availability of an application capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStatus {
    Enabled,
    Restricted,
    PendingReview,
}

/// Public reason why an application capability is not enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStatusReason {
    SetupIncomplete,
    AccountUnderReview,
    AccountRestricted,
    AccountInactive,
}

/// A setup item that must be completed before a capability can be enabled.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapabilityRequirement {
    pub code: String,
    pub description: String,
    pub due_at: Option<crate::Timestamp>,
}

/// Requirements that currently prevent a capability from being enabled.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapabilityRequirements {
    pub currently_due: Vec<CapabilityRequirement>,
}

/// The state of one commerce capability.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Capability {
    pub status: CapabilityStatus,
    pub status_changed_at: crate::Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_reason: Option<CapabilityStatusReason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements: Option<CapabilityRequirements>,
}

/// Payment and payout capabilities available to the authenticated app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Capabilities {
    pub payments: Capability,
    pub payouts: Capability,
}

/// Known capability states currently exposed on an application resource.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct CapabilityProjection {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payments: Option<Capability>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payouts: Option<Capability>,
}
