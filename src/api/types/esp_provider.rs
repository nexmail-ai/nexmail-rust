pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EspProvider {
    /// Provider identifier, e.g. klaviyo, mailchimp
    #[serde(default)]
    pub provider: String,
    /// Display name
    #[serde(rename = "displayName")]
    #[serde(default)]
    pub display_name: String,
    /// What this provider supports: template export, campaign creation, audiences
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<HashMap<String, serde_json::Value>>,
}

impl EspProvider {
    pub fn builder() -> EspProviderBuilder {
        <EspProviderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspProviderBuilder {
    provider: Option<String>,
    display_name: Option<String>,
    capabilities: Option<HashMap<String, serde_json::Value>>,
}

impl EspProviderBuilder {
    pub fn provider(mut self, value: impl Into<String>) -> Self {
        self.provider = Some(value.into());
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    pub fn capabilities(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.capabilities = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspProvider`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](EspProviderBuilder::provider)
    /// - [`display_name`](EspProviderBuilder::display_name)
    pub fn build(self) -> Result<EspProvider, BuildError> {
        Ok(EspProvider {
            provider: self
                .provider
                .ok_or_else(|| BuildError::missing_field("provider"))?,
            display_name: self
                .display_name
                .ok_or_else(|| BuildError::missing_field("display_name"))?,
            capabilities: self.capabilities,
        })
    }
}
