pub use crate::prelude::*;

/// blocker means the email should not be sent as-is
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PreflightFindingSeverity {
    Blocker,
    Warning,
    Info,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PreflightFindingSeverity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Blocker => serializer.serialize_str("blocker"),
            Self::Warning => serializer.serialize_str("warning"),
            Self::Info => serializer.serialize_str("info"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PreflightFindingSeverity {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "blocker" => Ok(Self::Blocker),
            "warning" => Ok(Self::Warning),
            "info" => Ok(Self::Info),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PreflightFindingSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Blocker => write!(f, "blocker"),
            Self::Warning => write!(f, "warning"),
            Self::Info => write!(f, "info"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for PreflightFindingSeverity {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
