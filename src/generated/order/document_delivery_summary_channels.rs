//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Accepted delivery totals grouped by channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentDeliverySummaryChannels {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<super::DocumentDeliveryChannelSummary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sms: Option<super::DocumentDeliveryChannelSummary>,
}
