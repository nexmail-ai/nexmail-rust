pub use crate::prelude::*;

/// Query parameters for omnichannelDrafts
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OmnichannelDraftsQueryRequest {
    #[serde(rename = "espProvider")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub esp_provider: Option<String>,
}

impl OmnichannelDraftsQueryRequest {
    pub fn builder() -> OmnichannelDraftsQueryRequestBuilder {
        <OmnichannelDraftsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OmnichannelDraftsQueryRequestBuilder {
    esp_provider: Option<String>,
}

impl OmnichannelDraftsQueryRequestBuilder {
    pub fn esp_provider(mut self, value: impl Into<String>) -> Self {
        self.esp_provider = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`OmnichannelDraftsQueryRequest`].
    pub fn build(self) -> Result<OmnichannelDraftsQueryRequest, BuildError> {
        Ok(OmnichannelDraftsQueryRequest {
            esp_provider: self.esp_provider,
        })
    }
}
