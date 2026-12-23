pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SendEstimateResponse {
    #[serde(default)]
    pub data: SendEstimate,
}

impl SendEstimateResponse {
    pub fn builder() -> SendEstimateResponseBuilder {
        <SendEstimateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendEstimateResponseBuilder {
    data: Option<SendEstimate>,
}

impl SendEstimateResponseBuilder {
    pub fn data(mut self, value: SendEstimate) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendEstimateResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](SendEstimateResponseBuilder::data)
    pub fn build(self) -> Result<SendEstimateResponse, BuildError> {
        Ok(SendEstimateResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
