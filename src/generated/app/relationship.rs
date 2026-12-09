//! Generated, typed Inttegro domain or request value. Do not edit manually.

use serde::{Deserialize, Serialize};

/// Typed Inttegro domain value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relationship {
    pub id: String,
    pub kind: super::RelationshipKind,
    pub parent: super::RelationshipParent,
    pub status: super::RelationshipStatus,
    pub created_at: crate::Timestamp,
}
