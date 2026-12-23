pub use crate::prelude::*;

/// Set when the whole batch was dropped without error
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OnsiteIngestResultDropped {
    Consent,
    Bot,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for OnsiteIngestResultDropped {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Consent => serializer.serialize_str("consent"),
            Self::Bot => serializer.serialize_str("bot"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for OnsiteIngestResultDropped {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "consent" => Ok(Self::Consent),
            "bot" => Ok(Self::Bot),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for OnsiteIngestResultDropped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Consent => write!(f, "consent"),
            Self::Bot => write!(f, "bot"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for OnsiteIngestResultDropped {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
