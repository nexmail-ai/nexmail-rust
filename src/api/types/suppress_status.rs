pub use crate::prelude::*;

/// already_suppressed: the address already had a weightier or equal suppression; nothing was written
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SuppressStatus {
    Suppressed,
    AlreadySuppressed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SuppressStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Suppressed => serializer.serialize_str("suppressed"),
            Self::AlreadySuppressed => serializer.serialize_str("already_suppressed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SuppressStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "suppressed" => Ok(Self::Suppressed),
            "already_suppressed" => Ok(Self::AlreadySuppressed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SuppressStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Suppressed => write!(f, "suppressed"),
            Self::AlreadySuppressed => write!(f, "already_suppressed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for SuppressStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
