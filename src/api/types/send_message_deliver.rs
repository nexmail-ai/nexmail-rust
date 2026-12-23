pub use crate::prelude::*;

/// With both push and email. all: each person gets both. first_reachable: the push, and the email only for people with no phone that takes pushes.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SendMessageDeliver {
    All,
    FirstReachable,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SendMessageDeliver {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::All => serializer.serialize_str("all"),
            Self::FirstReachable => serializer.serialize_str("first_reachable"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SendMessageDeliver {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "all" => Ok(Self::All),
            "first_reachable" => Ok(Self::FirstReachable),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SendMessageDeliver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => write!(f, "all"),
            Self::FirstReachable => write!(f, "first_reachable"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for SendMessageDeliver {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
