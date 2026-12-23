pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BulkProductUpsertResponse {
    /// Items that succeeded
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub upserted: f64,
    /// Items that failed
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub failed: f64,
    /// Per-item outcome, in request order. A failing item does not roll back the rest of the batch.
    #[serde(default)]
    pub results: Vec<BulkProductResult>,
}

impl BulkProductUpsertResponse {
    pub fn builder() -> BulkProductUpsertResponseBuilder {
        <BulkProductUpsertResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkProductUpsertResponseBuilder {
    upserted: Option<f64>,
    failed: Option<f64>,
    results: Option<Vec<BulkProductResult>>,
}

impl BulkProductUpsertResponseBuilder {
    pub fn upserted(mut self, value: f64) -> Self {
        self.upserted = Some(value);
        self
    }

    pub fn failed(mut self, value: f64) -> Self {
        self.failed = Some(value);
        self
    }

    pub fn results(mut self, value: Vec<BulkProductResult>) -> Self {
        self.results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkProductUpsertResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`upserted`](BulkProductUpsertResponseBuilder::upserted)
    /// - [`failed`](BulkProductUpsertResponseBuilder::failed)
    /// - [`results`](BulkProductUpsertResponseBuilder::results)
    pub fn build(self) -> Result<BulkProductUpsertResponse, BuildError> {
        Ok(BulkProductUpsertResponse {
            upserted: self
                .upserted
                .ok_or_else(|| BuildError::missing_field("upserted"))?,
            failed: self
                .failed
                .ok_or_else(|| BuildError::missing_field("failed"))?,
            results: self
                .results
                .ok_or_else(|| BuildError::missing_field("results"))?,
        })
    }
}
