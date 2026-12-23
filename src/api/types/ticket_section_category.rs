pub use crate::prelude::*;

/// Which section a `section` ticket produces. Null on every other type.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TicketSectionCategory {
    Footer,
    Header,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TicketSectionCategory {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Footer => serializer.serialize_str("footer"),
            Self::Header => serializer.serialize_str("header"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TicketSectionCategory {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "footer" => Ok(Self::Footer),
            "header" => Ok(Self::Header),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TicketSectionCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Footer => write!(f, "footer"),
            Self::Header => write!(f, "header"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for TicketSectionCategory {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
