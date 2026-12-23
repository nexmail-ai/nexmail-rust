pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SendTotalsResponse {
    #[serde(default)]
    pub data: SendTotals,
}

impl SendTotalsResponse {
    pub fn builder() -> SendTotalsResponseBuilder {
        <SendTotalsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendTotalsResponseBuilder {
    data: Option<SendTotals>,
}

impl SendTotalsResponseBuilder {
    pub fn data(mut self, value: SendTotals) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendTotalsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](SendTotalsResponseBuilder::data)
    pub fn build(self) -> Result<SendTotalsResponse, BuildError> {
        Ok(SendTotalsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
