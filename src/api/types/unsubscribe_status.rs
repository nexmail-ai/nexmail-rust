pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UnsubscribeStatus {
    Unsubscribed,
    NotSubscribed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UnsubscribeStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unsubscribed => serializer.serialize_str("unsubscribed"),
            Self::NotSubscribed => serializer.serialize_str("not_subscribed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UnsubscribeStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "unsubscribed" => Ok(Self::Unsubscribed),
            "not_subscribed" => Ok(Self::NotSubscribed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UnsubscribeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsubscribed => write!(f, "unsubscribed"),
            Self::NotSubscribed => write!(f, "not_subscribed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for UnsubscribeStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
