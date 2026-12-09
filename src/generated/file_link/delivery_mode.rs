//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// A typed `DeliveryMode` value used by the Inttegro API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DeliveryMode {
    #[serde(rename = "redirect")]
    Redirect,
    #[serde(rename = "download")]
    Download,
    #[serde(rename = "inline")]
    Inline,
}
