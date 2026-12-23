pub use crate::prelude::*;

/// Accepted and ignored. Design ambition and the live-text against screenshot mix are now decided by the producer from the brand's package and the brief, which is more than this request carries, so a mode set here would override a better-informed choice. Ask for what you want in the prompt instead.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GenerateTemplateCreativeMode {
    TextHeavy,
    Structured,
    Balanced,
    Expressive,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GenerateTemplateCreativeMode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::TextHeavy => serializer.serialize_str("text-heavy"),
            Self::Structured => serializer.serialize_str("structured"),
            Self::Balanced => serializer.serialize_str("balanced"),
            Self::Expressive => serializer.serialize_str("expressive"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GenerateTemplateCreativeMode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "text-heavy" => Ok(Self::TextHeavy),
            "structured" => Ok(Self::Structured),
            "balanced" => Ok(Self::Balanced),
            "expressive" => Ok(Self::Expressive),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GenerateTemplateCreativeMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TextHeavy => write!(f, "text-heavy"),
            Self::Structured => write!(f, "structured"),
            Self::Balanced => write!(f, "balanced"),
            Self::Expressive => write!(f, "expressive"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for GenerateTemplateCreativeMode {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
