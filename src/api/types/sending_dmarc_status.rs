pub use crate::prelude::*;

/// found: _dmarc.<domain> has a DMARC record. inherited: it has none, and the organizational domain's record covers it. missing: neither has one (optional; add the recommended record). not_checked: no lookup yet
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SendingDmarcStatus {
    Found,
    Inherited,
    Missing,
    NotChecked,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SendingDmarcStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Found => serializer.serialize_str("found"),
            Self::Inherited => serializer.serialize_str("inherited"),
            Self::Missing => serializer.serialize_str("missing"),
            Self::NotChecked => serializer.serialize_str("not_checked"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SendingDmarcStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "found" => Ok(Self::Found),
            "inherited" => Ok(Self::Inherited),
            "missing" => Ok(Self::Missing),
            "not_checked" => Ok(Self::NotChecked),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SendingDmarcStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Found => write!(f, "found"),
            Self::Inherited => write!(f, "inherited"),
            Self::Missing => write!(f, "missing"),
            Self::NotChecked => write!(f, "not_checked"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for SendingDmarcStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
