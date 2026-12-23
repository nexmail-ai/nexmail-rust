pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BulkProductResult {
    /// externalId this result refers to
    #[serde(rename = "externalId")]
    #[serde(default)]
    pub external_id: String,
    #[serde(default)]
    pub status: BulkProductResultStatus,
    /// nexmail product id when upserted
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Why this item failed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl BulkProductResult {
    pub fn builder() -> BulkProductResultBuilder {
        <BulkProductResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkProductResultBuilder {
    external_id: Option<String>,
    status: Option<BulkProductResultStatus>,
    id: Option<String>,
    error: Option<String>,
}

impl BulkProductResultBuilder {
    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: BulkProductResultStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BulkProductResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`external_id`](BulkProductResultBuilder::external_id)
    /// - [`status`](BulkProductResultBuilder::status)
    pub fn build(self) -> Result<BulkProductResult, BuildError> {
        Ok(BulkProductResult {
            external_id: self
                .external_id
                .ok_or_else(|| BuildError::missing_field("external_id"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            id: self.id,
            error: self.error,
        })
    }
}
