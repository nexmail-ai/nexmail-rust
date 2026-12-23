pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SendingDnsRecordPurpose {
    Dkim,
    MailFrom,
    Dmarc,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SendingDnsRecordPurpose {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Dkim => serializer.serialize_str("dkim"),
            Self::MailFrom => serializer.serialize_str("mail_from"),
            Self::Dmarc => serializer.serialize_str("dmarc"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SendingDnsRecordPurpose {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "dkim" => Ok(Self::Dkim),
            "mail_from" => Ok(Self::MailFrom),
            "dmarc" => Ok(Self::Dmarc),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SendingDnsRecordPurpose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dkim => write!(f, "dkim"),
            Self::MailFrom => write!(f, "mail_from"),
            Self::Dmarc => write!(f, "dmarc"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for SendingDnsRecordPurpose {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
