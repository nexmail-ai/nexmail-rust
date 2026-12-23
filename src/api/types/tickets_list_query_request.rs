pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TicketsListQueryRequest {
    /// Max 100, default 50
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Only the ticket commissioned with this externalId
    #[serde(rename = "externalId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
}

impl TicketsListQueryRequest {
    pub fn builder() -> TicketsListQueryRequestBuilder {
        <TicketsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketsListQueryRequestBuilder {
    limit: Option<i64>,
    offset: Option<i64>,
    external_id: Option<String>,
}

impl TicketsListQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TicketsListQueryRequest`].
    pub fn build(self) -> Result<TicketsListQueryRequest, BuildError> {
        Ok(TicketsListQueryRequest {
            limit: self.limit,
            offset: self.offset,
            external_id: self.external_id,
        })
    }
}
