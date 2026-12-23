pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BulkSubscribeResponse {
    #[serde(default)]
    pub data: BulkSubscribeResult,
}

impl BulkSubscribeResponse {
    pub fn builder() -> BulkSubscribeResponseBuilder {
        <BulkSubscribeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkSubscribeResponseBuilder {
    data: Option<BulkSubscribeResult>,
}

impl BulkSubscribeResponseBuilder {
    pub fn data(mut self, value: BulkSubscribeResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkSubscribeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](BulkSubscribeResponseBuilder::data)
    pub fn build(self) -> Result<BulkSubscribeResponse, BuildError> {
        Ok(BulkSubscribeResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
