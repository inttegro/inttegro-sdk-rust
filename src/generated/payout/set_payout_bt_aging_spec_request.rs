use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
pub struct PayoutBTAgingSpecSelection {
    pub id: PayoutBTAgingSpecId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetPayoutBTAgingSpecRequest {
    pub bt_aging_spec: PayoutBTAgingSpecSelection,
}
