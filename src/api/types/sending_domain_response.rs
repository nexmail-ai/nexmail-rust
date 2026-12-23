pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SendingDomainResponse {
    #[serde(default)]
    pub data: SendingDomainState,
}

impl SendingDomainResponse {
    pub fn builder() -> SendingDomainResponseBuilder {
        <SendingDomainResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendingDomainResponseBuilder {
    data: Option<SendingDomainState>,
}

impl SendingDomainResponseBuilder {
    pub fn data(mut self, value: SendingDomainState) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendingDomainResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](SendingDomainResponseBuilder::data)
    pub fn build(self) -> Result<SendingDomainResponse, BuildError> {
        Ok(SendingDomainResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
