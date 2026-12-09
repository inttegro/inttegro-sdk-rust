//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresentationBuyPage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<super::PresentationBuyPageText>,
}
