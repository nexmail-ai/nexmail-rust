pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UnsubscribeResponse {
    pub data: UnsubscribeResult,
}

impl UnsubscribeResponse {
    pub fn builder() -> UnsubscribeResponseBuilder {
        <UnsubscribeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UnsubscribeResponseBuilder {
    data: Option<UnsubscribeResult>,
}

impl UnsubscribeResponseBuilder {
    pub fn data(mut self, value: UnsubscribeResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UnsubscribeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](UnsubscribeResponseBuilder::data)
    pub fn build(self) -> Result<UnsubscribeResponse, BuildError> {
        Ok(UnsubscribeResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
