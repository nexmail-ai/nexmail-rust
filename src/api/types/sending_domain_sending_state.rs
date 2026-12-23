pub use crate::prelude::*;

/// Whether the brand may send right now; auto_paused when bounce or complaint rates crossed the line
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SendingDomainSendingState {
    Active,
    Paused,
    AutoPaused,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SendingDomainSendingState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Active => serializer.serialize_str("active"),
            Self::Paused => serializer.serialize_str("paused"),
            Self::AutoPaused => serializer.serialize_str("auto_paused"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SendingDomainSendingState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "active" => Ok(Self::Active),
            "paused" => Ok(Self::Paused),
            "auto_paused" => Ok(Self::AutoPaused),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SendingDomainSendingState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Active => write!(f, "active"),
            Self::Paused => write!(f, "paused"),
            Self::AutoPaused => write!(f, "auto_paused"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for SendingDomainSendingState {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
