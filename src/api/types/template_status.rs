pub use crate::prelude::*;

/// Where the most recent generation or edit got to. Poll on this rather than on html: generating means a turn is still running and html is expected; ready means html is present and the email is fetchable; needs_input means the turn ended deliberately without an email because the agent needs something from you, and no amount of further polling will change that; failed means the turn errored. Subject and preview text can be populated in every one of these states, so their presence is not a completion signal.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TemplateStatus {
    Generating,
    Ready,
    NeedsInput,
    Failed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TemplateStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Generating => serializer.serialize_str("generating"),
            Self::Ready => serializer.serialize_str("ready"),
            Self::NeedsInput => serializer.serialize_str("needs_input"),
            Self::Failed => serializer.serialize_str("failed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TemplateStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "generating" => Ok(Self::Generating),
            "ready" => Ok(Self::Ready),
            "needs_input" => Ok(Self::NeedsInput),
            "failed" => Ok(Self::Failed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TemplateStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Generating => write!(f, "generating"),
            Self::Ready => write!(f, "ready"),
            Self::NeedsInput => write!(f, "needs_input"),
            Self::Failed => write!(f, "failed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for TemplateStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
