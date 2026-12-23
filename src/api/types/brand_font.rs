pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BrandFont {
    #[serde(default)]
    pub family: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<HashMap<String, serde_json::Value>>,
}

impl BrandFont {
    pub fn builder() -> BrandFontBuilder {
        <BrandFontBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandFontBuilder {
    family: Option<String>,
    role: Option<HashMap<String, serde_json::Value>>,
    weight: Option<HashMap<String, serde_json::Value>>,
}

impl BrandFontBuilder {
    pub fn family(mut self, value: impl Into<String>) -> Self {
        self.family = Some(value.into());
        self
    }

    pub fn role(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.role = Some(value);
        self
    }

    pub fn weight(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.weight = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BrandFont`].
    /// This method will fail if any of the following fields are not set:
    /// - [`family`](BrandFontBuilder::family)
    pub fn build(self) -> Result<BrandFont, BuildError> {
        Ok(BrandFont {
            family: self
                .family
                .ok_or_else(|| BuildError::missing_field("family"))?,
            role: self.role,
            weight: self.weight,
        })
    }
}
