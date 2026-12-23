pub use crate::prelude::*;

/// active entries are used when designing. proposed entries were learned by nexmail and wait for review in the app; rejected, stale and superseded entries are not used.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum KnowledgeEntryStatus {
    Proposed,
    Active,
    Rejected,
    Stale,
    Superseded,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for KnowledgeEntryStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Proposed => serializer.serialize_str("proposed"),
            Self::Active => serializer.serialize_str("active"),
            Self::Rejected => serializer.serialize_str("rejected"),
            Self::Stale => serializer.serialize_str("stale"),
            Self::Superseded => serializer.serialize_str("superseded"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for KnowledgeEntryStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "proposed" => Ok(Self::Proposed),
            "active" => Ok(Self::Active),
            "rejected" => Ok(Self::Rejected),
            "stale" => Ok(Self::Stale),
            "superseded" => Ok(Self::Superseded),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for KnowledgeEntryStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Proposed => write!(f, "proposed"),
            Self::Active => write!(f, "active"),
            Self::Rejected => write!(f, "rejected"),
            Self::Stale => write!(f, "stale"),
            Self::Superseded => write!(f, "superseded"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for KnowledgeEntryStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
