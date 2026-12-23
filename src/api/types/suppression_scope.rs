pub use crate::prelude::*;

/// global: a hard bounce, which blocks the address for every brand; client: this brand only
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SuppressionScope {
    Global,
    Client,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SuppressionScope {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Global => serializer.serialize_str("global"),
            Self::Client => serializer.serialize_str("client"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SuppressionScope {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "global" => Ok(Self::Global),
            "client" => Ok(Self::Client),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SuppressionScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Global => write!(f, "global"),
            Self::Client => write!(f, "client"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for SuppressionScope {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
