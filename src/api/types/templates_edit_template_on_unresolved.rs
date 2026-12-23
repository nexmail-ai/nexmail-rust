pub use crate::prelude::*;

/// Accepted and ignored. Same as on generation.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EditTemplateOnUnresolved {
    BestEffort,
    Ask,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EditTemplateOnUnresolved {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::BestEffort => serializer.serialize_str("best_effort"),
            Self::Ask => serializer.serialize_str("ask"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EditTemplateOnUnresolved {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "best_effort" => Ok(Self::BestEffort),
            "ask" => Ok(Self::Ask),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EditTemplateOnUnresolved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BestEffort => write!(f, "best_effort"),
            Self::Ask => write!(f, "ask"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for EditTemplateOnUnresolved {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
