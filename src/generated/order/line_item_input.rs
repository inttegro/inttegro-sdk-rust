//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LineItemInput {
    LineItemInput(crate::product::LineItemInput),
    FeeLineItemInput(super::FeeLineItemInput),
    ShippingLineItemInput(super::ShippingLineItemInput),
}
