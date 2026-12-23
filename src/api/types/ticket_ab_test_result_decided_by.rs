pub use crate::prelude::*;

/// What settled it: our own significance math, your platform reporting its own pick, or the window closing. Null while pending.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TicketAbTestResultDecidedBy {
    ZTest,
    RevenueLift,
    InconclusiveTimeout,
    EspReported,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TicketAbTestResultDecidedBy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::ZTest => serializer.serialize_str("z-test"),
            Self::RevenueLift => serializer.serialize_str("revenue-lift"),
            Self::InconclusiveTimeout => serializer.serialize_str("inconclusive-timeout"),
            Self::EspReported => serializer.serialize_str("esp-reported"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TicketAbTestResultDecidedBy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "z-test" => Ok(Self::ZTest),
            "revenue-lift" => Ok(Self::RevenueLift),
            "inconclusive-timeout" => Ok(Self::InconclusiveTimeout),
            "esp-reported" => Ok(Self::EspReported),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TicketAbTestResultDecidedBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZTest => write!(f, "z-test"),
            Self::RevenueLift => write!(f, "revenue-lift"),
            Self::InconclusiveTimeout => write!(f, "inconclusive-timeout"),
            Self::EspReported => write!(f, "esp-reported"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for TicketAbTestResultDecidedBy {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
