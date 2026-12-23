pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BulkSubscribeResult {
    /// One per person, in request order
    #[serde(default)]
    pub results: Vec<BulkSubscribeResultItem>,
}

impl BulkSubscribeResult {
    pub fn builder() -> BulkSubscribeResultBuilder {
        <BulkSubscribeResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkSubscribeResultBuilder {
    results: Option<Vec<BulkSubscribeResultItem>>,
}

impl BulkSubscribeResultBuilder {
    pub fn results(mut self, value: Vec<BulkSubscribeResultItem>) -> Self {
        self.results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkSubscribeResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](BulkSubscribeResultBuilder::results)
    pub fn build(self) -> Result<BulkSubscribeResult, BuildError> {
        Ok(BulkSubscribeResult {
            results: self
                .results
                .ok_or_else(|| BuildError::missing_field("results"))?,
        })
    }
}
