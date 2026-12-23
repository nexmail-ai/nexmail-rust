pub use crate::prelude::*;

/// Machine-readable form of error, for branching without matching on prose. clarification_required pairs with status needs_input: the turn stopped deliberately and the message is the question to answer. generation_failed pairs with status failed: the turn errored. Null whenever error is null.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TemplateErrorCode {
    ClarificationRequired,
    GenerationFailed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TemplateErrorCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::ClarificationRequired => serializer.serialize_str("clarification_required"),
            Self::GenerationFailed => serializer.serialize_str("generation_failed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TemplateErrorCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "clarification_required" => Ok(Self::ClarificationRequired),
            "generation_failed" => Ok(Self::GenerationFailed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TemplateErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClarificationRequired => write!(f, "clarification_required"),
            Self::GenerationFailed => write!(f, "generation_failed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for TemplateErrorCode {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
