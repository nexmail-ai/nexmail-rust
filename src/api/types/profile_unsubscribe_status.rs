pub use crate::prelude::*;

/// already_unsubscribed: nothing changed and no consent record was written
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProfileUnsubscribeStatus {
    Unsubscribed,
    AlreadyUnsubscribed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ProfileUnsubscribeStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unsubscribed => serializer.serialize_str("unsubscribed"),
            Self::AlreadyUnsubscribed => serializer.serialize_str("already_unsubscribed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ProfileUnsubscribeStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "unsubscribed" => Ok(Self::Unsubscribed),
            "already_unsubscribed" => Ok(Self::AlreadyUnsubscribed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ProfileUnsubscribeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsubscribed => write!(f, "unsubscribed"),
            Self::AlreadyUnsubscribed => write!(f, "already_unsubscribed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for ProfileUnsubscribeStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
