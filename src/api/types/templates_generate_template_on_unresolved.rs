pub use crate::prelude::*;

/// Accepted and ignored. It chose between building around an unresolvable reference and ending the turn with a question, and neither happens now: the brief goes to a producer, and anything that cannot be settled from it and the brand package is raised on the ticket rather than ending the work. Watch blocked and blockedReason on the ticket for that. Passing attachedProductIds still avoids the situation entirely.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GenerateTemplateOnUnresolved {
    BestEffort,
    Ask,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GenerateTemplateOnUnresolved {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::BestEffort => serializer.serialize_str("best_effort"),
            Self::Ask => serializer.serialize_str("ask"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GenerateTemplateOnUnresolved {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "best_effort" => Ok(Self::BestEffort),
            "ask" => Ok(Self::Ask),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GenerateTemplateOnUnresolved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BestEffort => write!(f, "best_effort"),
            Self::Ask => write!(f, "ask"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for GenerateTemplateOnUnresolved {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
