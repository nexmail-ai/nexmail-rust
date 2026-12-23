pub use crate::prelude::*;

/// Where the test is.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TicketAbTestResultStatus {
    Pending,
    Decided,
    Inconclusive,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TicketAbTestResultStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Pending => serializer.serialize_str("pending"),
            Self::Decided => serializer.serialize_str("decided"),
            Self::Inconclusive => serializer.serialize_str("inconclusive"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TicketAbTestResultStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "pending" => Ok(Self::Pending),
            "decided" => Ok(Self::Decided),
            "inconclusive" => Ok(Self::Inconclusive),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TicketAbTestResultStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pending => write!(f, "pending"),
            Self::Decided => write!(f, "decided"),
            Self::Inconclusive => write!(f, "inconclusive"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for TicketAbTestResultStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
