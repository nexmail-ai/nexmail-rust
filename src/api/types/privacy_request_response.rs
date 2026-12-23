pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PrivacyRequestResponse {
    pub data: PrivacyRequest,
}

impl PrivacyRequestResponse {
    pub fn builder() -> PrivacyRequestResponseBuilder {
        <PrivacyRequestResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PrivacyRequestResponseBuilder {
    data: Option<PrivacyRequest>,
}

impl PrivacyRequestResponseBuilder {
    pub fn data(mut self, value: PrivacyRequest) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PrivacyRequestResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PrivacyRequestResponseBuilder::data)
    pub fn build(self) -> Result<PrivacyRequestResponse, BuildError> {
        Ok(PrivacyRequestResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
