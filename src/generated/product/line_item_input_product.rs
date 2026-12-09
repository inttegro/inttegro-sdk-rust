//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LineItemInputProduct {
    InlineDetailsInput(super::InlineDetailsInput),
    CatalogWithPriceDataInput(super::CatalogWithPriceDataInput),
    CatalogWithPriceReferenceInput(super::CatalogWithPriceReferenceInput),
}
