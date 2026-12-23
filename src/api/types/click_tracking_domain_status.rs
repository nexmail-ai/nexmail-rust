pub use crate::prelude::*;

/// pending_dns: waiting for the CNAME. pending_cert: the certificate is issuing. verifying: waiting for the HTTPS check. active: links and opens use it. failed: gave up, or switched back to the default tracking domain. removing: being switched back. removed: no longer used
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ClickTrackingDomainStatus {
    PendingDns,
    PendingCert,
    Verifying,
    Active,
    Failed,
    Removing,
    Removed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ClickTrackingDomainStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PendingDns => serializer.serialize_str("pending_dns"),
            Self::PendingCert => serializer.serialize_str("pending_cert"),
            Self::Verifying => serializer.serialize_str("verifying"),
            Self::Active => serializer.serialize_str("active"),
            Self::Failed => serializer.serialize_str("failed"),
            Self::Removing => serializer.serialize_str("removing"),
            Self::Removed => serializer.serialize_str("removed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ClickTrackingDomainStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "pending_dns" => Ok(Self::PendingDns),
            "pending_cert" => Ok(Self::PendingCert),
            "verifying" => Ok(Self::Verifying),
            "active" => Ok(Self::Active),
            "failed" => Ok(Self::Failed),
            "removing" => Ok(Self::Removing),
            "removed" => Ok(Self::Removed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ClickTrackingDomainStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PendingDns => write!(f, "pending_dns"),
            Self::PendingCert => write!(f, "pending_cert"),
            Self::Verifying => write!(f, "verifying"),
            Self::Active => write!(f, "active"),
            Self::Failed => write!(f, "failed"),
            Self::Removing => write!(f, "removing"),
            Self::Removed => write!(f, "removed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for ClickTrackingDomainStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
