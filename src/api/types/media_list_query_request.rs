pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MediaListQueryRequest {
    /// e.g. product, lifestyle, logo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Max 200, default 60
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl MediaListQueryRequest {
    pub fn builder() -> MediaListQueryRequestBuilder {
        <MediaListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MediaListQueryRequestBuilder {
    category: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

impl MediaListQueryRequestBuilder {
    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MediaListQueryRequest`].
    pub fn build(self) -> Result<MediaListQueryRequest, BuildError> {
        Ok(MediaListQueryRequest {
            category: self.category,
            limit: self.limit,
            offset: self.offset,
        })
    }
}
