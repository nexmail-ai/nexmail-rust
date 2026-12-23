pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SubscribeResponse {
    pub data: SubscribeResult,
}

impl SubscribeResponse {
    pub fn builder() -> SubscribeResponseBuilder {
        <SubscribeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscribeResponseBuilder {
    data: Option<SubscribeResult>,
}

impl SubscribeResponseBuilder {
    pub fn data(mut self, value: SubscribeResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscribeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](SubscribeResponseBuilder::data)
    pub fn build(self) -> Result<SubscribeResponse, BuildError> {
        Ok(SubscribeResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
