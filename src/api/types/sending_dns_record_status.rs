pub use crate::prelude::*;

/// As of the last check: DKIM, MX and SPF from the email provider, DMARC from a DNS lookup (verified when covered, not_checked when no record was found)
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SendingDnsRecordStatus {
    Verified,
    Pending,
    Failed,
    NotChecked,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SendingDnsRecordStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Verified => serializer.serialize_str("verified"),
            Self::Pending => serializer.serialize_str("pending"),
            Self::Failed => serializer.serialize_str("failed"),
            Self::NotChecked => serializer.serialize_str("not_checked"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SendingDnsRecordStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "verified" => Ok(Self::Verified),
            "pending" => Ok(Self::Pending),
            "failed" => Ok(Self::Failed),
            "not_checked" => Ok(Self::NotChecked),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SendingDnsRecordStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Verified => write!(f, "verified"),
            Self::Pending => write!(f, "pending"),
            Self::Failed => write!(f, "failed"),
            Self::NotChecked => write!(f, "not_checked"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for SendingDnsRecordStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
