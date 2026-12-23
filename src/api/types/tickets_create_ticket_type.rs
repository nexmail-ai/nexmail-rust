pub use crate::prelude::*;

/// What to produce. `email` is a whole campaign email; `section` is one reusable block for the brand library and needs sectionCategory.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateTicketType {
    Email,
    Section,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateTicketType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Email => serializer.serialize_str("email"),
            Self::Section => serializer.serialize_str("section"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateTicketType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "email" => Ok(Self::Email),
            "section" => Ok(Self::Section),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateTicketType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Email => write!(f, "email"),
            Self::Section => write!(f, "section"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for CreateTicketType {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
