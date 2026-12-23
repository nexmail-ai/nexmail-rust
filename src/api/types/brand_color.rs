pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BrandColor {
    #[serde(default)]
    pub hex: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<HashMap<String, serde_json::Value>>,
}

impl BrandColor {
    pub fn builder() -> BrandColorBuilder {
        <BrandColorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandColorBuilder {
    hex: Option<String>,
    role: Option<HashMap<String, serde_json::Value>>,
    name: Option<HashMap<String, serde_json::Value>>,
}

impl BrandColorBuilder {
    pub fn hex(mut self, value: impl Into<String>) -> Self {
        self.hex = Some(value.into());
        self
    }

    pub fn role(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.role = Some(value);
        self
    }

    pub fn name(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.name = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BrandColor`].
    /// This method will fail if any of the following fields are not set:
    /// - [`hex`](BrandColorBuilder::hex)
    pub fn build(self) -> Result<BrandColor, BuildError> {
        Ok(BrandColor {
            hex: self.hex.ok_or_else(|| BuildError::missing_field("hex"))?,
            role: self.role,
            name: self.name,
        })
    }
}
