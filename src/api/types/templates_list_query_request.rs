pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TemplatesListQueryRequest {
    /// Max 100, default 50
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl TemplatesListQueryRequest {
    pub fn builder() -> TemplatesListQueryRequestBuilder {
        <TemplatesListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TemplatesListQueryRequestBuilder {
    limit: Option<i64>,
    offset: Option<i64>,
}

impl TemplatesListQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TemplatesListQueryRequest`].
    pub fn build(self) -> Result<TemplatesListQueryRequest, BuildError> {
        Ok(TemplatesListQueryRequest {
            limit: self.limit,
            offset: self.offset,
        })
    }
}
