pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OnsiteMessageType {
    Identify,
    Track,
    Page,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for OnsiteMessageType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Identify => serializer.serialize_str("identify"),
            Self::Track => serializer.serialize_str("track"),
            Self::Page => serializer.serialize_str("page"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for OnsiteMessageType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "identify" => Ok(Self::Identify),
            "track" => Ok(Self::Track),
            "page" => Ok(Self::Page),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for OnsiteMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Identify => write!(f, "identify"),
            Self::Track => write!(f, "track"),
            Self::Page => write!(f, "page"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for OnsiteMessageType {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
