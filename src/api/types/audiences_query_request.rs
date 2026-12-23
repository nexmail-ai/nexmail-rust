pub use crate::prelude::*;

/// Query parameters for audiences
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AudiencesQueryRequest {
    #[serde(rename = "espProvider")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub esp_provider: Option<String>,
    /// Filter audiences by name. Matches across the whole account, not just one page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// Maximum audiences to return (default 200, max 500).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl AudiencesQueryRequest {
    pub fn builder() -> AudiencesQueryRequestBuilder {
        <AudiencesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AudiencesQueryRequestBuilder {
    esp_provider: Option<String>,
    search: Option<String>,
    limit: Option<i64>,
}

impl AudiencesQueryRequestBuilder {
    pub fn esp_provider(mut self, value: impl Into<String>) -> Self {
        self.esp_provider = Some(value.into());
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AudiencesQueryRequest`].
    pub fn build(self) -> Result<AudiencesQueryRequest, BuildError> {
        Ok(AudiencesQueryRequest {
            esp_provider: self.esp_provider,
            search: self.search,
            limit: self.limit,
        })
    }
}
