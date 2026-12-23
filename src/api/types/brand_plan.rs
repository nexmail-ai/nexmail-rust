pub use crate::prelude::*;

/// What the brand is created on. Required. white_glove_trial: not billed, on a timed Base trial (the whole service, no card, for the organization's trial length; refused for a Shopify-billed organization). white_glove: the Base plan, the managed service, billed on its add-on. figma_only: the Figma plugin add-on. An add-on plan is charged to the payment method on file; with none on file the brand waits on the billing page in the app until one is added.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BrandPlan {
    WhiteGloveTrial,
    WhiteGlove,
    FigmaOnly,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BrandPlan {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::WhiteGloveTrial => serializer.serialize_str("white_glove_trial"),
            Self::WhiteGlove => serializer.serialize_str("white_glove"),
            Self::FigmaOnly => serializer.serialize_str("figma_only"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BrandPlan {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "white_glove_trial" => Ok(Self::WhiteGloveTrial),
            "white_glove" => Ok(Self::WhiteGlove),
            "figma_only" => Ok(Self::FigmaOnly),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BrandPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WhiteGloveTrial => write!(f, "white_glove_trial"),
            Self::WhiteGlove => write!(f, "white_glove"),
            Self::FigmaOnly => write!(f, "figma_only"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for BrandPlan {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
