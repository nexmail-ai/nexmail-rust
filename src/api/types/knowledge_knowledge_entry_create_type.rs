pub use crate::prelude::*;

/// What kind of statement this is: fact, rule, preference, claim, audience, value_prop, or dont (something the brand never says or does).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum KnowledgeEntryCreateType {
    Fact,
    Rule,
    Preference,
    Claim,
    Audience,
    ValueProp,
    Dont,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for KnowledgeEntryCreateType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Fact => serializer.serialize_str("fact"),
            Self::Rule => serializer.serialize_str("rule"),
            Self::Preference => serializer.serialize_str("preference"),
            Self::Claim => serializer.serialize_str("claim"),
            Self::Audience => serializer.serialize_str("audience"),
            Self::ValueProp => serializer.serialize_str("value_prop"),
            Self::Dont => serializer.serialize_str("dont"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for KnowledgeEntryCreateType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "fact" => Ok(Self::Fact),
            "rule" => Ok(Self::Rule),
            "preference" => Ok(Self::Preference),
            "claim" => Ok(Self::Claim),
            "audience" => Ok(Self::Audience),
            "value_prop" => Ok(Self::ValueProp),
            "dont" => Ok(Self::Dont),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for KnowledgeEntryCreateType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fact => write!(f, "fact"),
            Self::Rule => write!(f, "rule"),
            Self::Preference => write!(f, "preference"),
            Self::Claim => write!(f, "claim"),
            Self::Audience => write!(f, "audience"),
            Self::ValueProp => write!(f, "value_prop"),
            Self::Dont => write!(f, "dont"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for KnowledgeEntryCreateType {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
