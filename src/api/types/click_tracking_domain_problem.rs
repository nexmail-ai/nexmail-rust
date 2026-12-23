pub use crate::prelude::*;

/// What the last check found wrong: dns_proxied (the record is proxied; set it to DNS only), caa_blocks_amazon (CAA records must allow amazon.com to issue), dns_wrong_target, https_check_failed, and so on
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ClickTrackingDomainProblem {
    DnsMissing,
    DnsProxied,
    DnsWrongTarget,
    CaaBlocksAmazon,
    CertificateFailed,
    HttpsCheckFailed,
    HostnameTaken,
    Expired,
    TrackingReverted,
    SendingDomainChanged,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ClickTrackingDomainProblem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::DnsMissing => serializer.serialize_str("dns_missing"),
            Self::DnsProxied => serializer.serialize_str("dns_proxied"),
            Self::DnsWrongTarget => serializer.serialize_str("dns_wrong_target"),
            Self::CaaBlocksAmazon => serializer.serialize_str("caa_blocks_amazon"),
            Self::CertificateFailed => serializer.serialize_str("certificate_failed"),
            Self::HttpsCheckFailed => serializer.serialize_str("https_check_failed"),
            Self::HostnameTaken => serializer.serialize_str("hostname_taken"),
            Self::Expired => serializer.serialize_str("expired"),
            Self::TrackingReverted => serializer.serialize_str("tracking_reverted"),
            Self::SendingDomainChanged => serializer.serialize_str("sending_domain_changed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ClickTrackingDomainProblem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "dns_missing" => Ok(Self::DnsMissing),
            "dns_proxied" => Ok(Self::DnsProxied),
            "dns_wrong_target" => Ok(Self::DnsWrongTarget),
            "caa_blocks_amazon" => Ok(Self::CaaBlocksAmazon),
            "certificate_failed" => Ok(Self::CertificateFailed),
            "https_check_failed" => Ok(Self::HttpsCheckFailed),
            "hostname_taken" => Ok(Self::HostnameTaken),
            "expired" => Ok(Self::Expired),
            "tracking_reverted" => Ok(Self::TrackingReverted),
            "sending_domain_changed" => Ok(Self::SendingDomainChanged),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ClickTrackingDomainProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DnsMissing => write!(f, "dns_missing"),
            Self::DnsProxied => write!(f, "dns_proxied"),
            Self::DnsWrongTarget => write!(f, "dns_wrong_target"),
            Self::CaaBlocksAmazon => write!(f, "caa_blocks_amazon"),
            Self::CertificateFailed => write!(f, "certificate_failed"),
            Self::HttpsCheckFailed => write!(f, "https_check_failed"),
            Self::HostnameTaken => write!(f, "hostname_taken"),
            Self::Expired => write!(f, "expired"),
            Self::TrackingReverted => write!(f, "tracking_reverted"),
            Self::SendingDomainChanged => write!(f, "sending_domain_changed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for ClickTrackingDomainProblem {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
