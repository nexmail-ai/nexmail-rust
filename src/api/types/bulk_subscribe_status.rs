pub use crate::prelude::*;

/// As POST /lists/{listId}/subscribe, per person: the list's opt-in setting decides subscribed or pending. failed: nothing was written for this person; see error.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BulkSubscribeStatus {
    Subscribed,
    AlreadySubscribed,
    Pending,
    Failed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BulkSubscribeStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Subscribed => serializer.serialize_str("subscribed"),
            Self::AlreadySubscribed => serializer.serialize_str("already_subscribed"),
            Self::Pending => serializer.serialize_str("pending"),
            Self::Failed => serializer.serialize_str("failed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BulkSubscribeStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "subscribed" => Ok(Self::Subscribed),
            "already_subscribed" => Ok(Self::AlreadySubscribed),
            "pending" => Ok(Self::Pending),
            "failed" => Ok(Self::Failed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BulkSubscribeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Subscribed => write!(f, "subscribed"),
            Self::AlreadySubscribed => write!(f, "already_subscribed"),
            Self::Pending => write!(f, "pending"),
            Self::Failed => write!(f, "failed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for BulkSubscribeStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
