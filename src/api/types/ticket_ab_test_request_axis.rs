pub use crate::prelude::*;

/// What to vary between the two versions. `subject_line` covers the subject and the preview text and ships one design; `hero` changes the top of the email and leaves everything below it identical; `full_design` changes the whole email. Omit it and nexmail chooses the axis from the brief.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TicketAbTestRequestAxis {
    SubjectLine,
    Hero,
    FullDesign,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TicketAbTestRequestAxis {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SubjectLine => serializer.serialize_str("subject_line"),
            Self::Hero => serializer.serialize_str("hero"),
            Self::FullDesign => serializer.serialize_str("full_design"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TicketAbTestRequestAxis {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "subject_line" => Ok(Self::SubjectLine),
            "hero" => Ok(Self::Hero),
            "full_design" => Ok(Self::FullDesign),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TicketAbTestRequestAxis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SubjectLine => write!(f, "subject_line"),
            Self::Hero => write!(f, "hero"),
            Self::FullDesign => write!(f, "full_design"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for TicketAbTestRequestAxis {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
