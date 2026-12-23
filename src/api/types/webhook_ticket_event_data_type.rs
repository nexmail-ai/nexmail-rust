pub use crate::prelude::*;

/// What the ticket produces
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WebhookTicketEventDataType {
    Email,
    Section,
    ConceptPack,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WebhookTicketEventDataType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Email => serializer.serialize_str("email"),
            Self::Section => serializer.serialize_str("section"),
            Self::ConceptPack => serializer.serialize_str("concept_pack"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WebhookTicketEventDataType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "email" => Ok(Self::Email),
            "section" => Ok(Self::Section),
            "concept_pack" => Ok(Self::ConceptPack),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WebhookTicketEventDataType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Email => write!(f, "email"),
            Self::Section => write!(f, "section"),
            Self::ConceptPack => write!(f, "concept_pack"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for WebhookTicketEventDataType {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
