pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UserDevicePermission {
    NotDetermined,
    Denied,
    Provisional,
    Granted,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UserDevicePermission {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NotDetermined => serializer.serialize_str("not_determined"),
            Self::Denied => serializer.serialize_str("denied"),
            Self::Provisional => serializer.serialize_str("provisional"),
            Self::Granted => serializer.serialize_str("granted"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UserDevicePermission {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "not_determined" => Ok(Self::NotDetermined),
            "denied" => Ok(Self::Denied),
            "provisional" => Ok(Self::Provisional),
            "granted" => Ok(Self::Granted),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UserDevicePermission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotDetermined => write!(f, "not_determined"),
            Self::Denied => write!(f, "denied"),
            Self::Provisional => write!(f, "provisional"),
            Self::Granted => write!(f, "granted"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for UserDevicePermission {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
