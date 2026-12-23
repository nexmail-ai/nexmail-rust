pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BrandsListQueryRequest {
    /// Max 100, default 50
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl BrandsListQueryRequest {
    pub fn builder() -> BrandsListQueryRequestBuilder {
        <BrandsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandsListQueryRequestBuilder {
    limit: Option<i64>,
    offset: Option<i64>,
}

impl BrandsListQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BrandsListQueryRequest`].
    pub fn build(self) -> Result<BrandsListQueryRequest, BuildError> {
        Ok(BrandsListQueryRequest {
            limit: self.limit,
            offset: self.offset,
        })
    }
}
