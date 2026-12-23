pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PreflightResultStatus {
    Pass,
    Warnings,
    Blocked,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PreflightResultStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Pass => serializer.serialize_str("pass"),
            Self::Warnings => serializer.serialize_str("warnings"),
            Self::Blocked => serializer.serialize_str("blocked"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PreflightResultStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "pass" => Ok(Self::Pass),
            "warnings" => Ok(Self::Warnings),
            "blocked" => Ok(Self::Blocked),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PreflightResultStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pass => write!(f, "pass"),
            Self::Warnings => write!(f, "warnings"),
            Self::Blocked => write!(f, "blocked"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for PreflightResultStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
