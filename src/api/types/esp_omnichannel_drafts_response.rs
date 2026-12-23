pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EspOmnichannelDraftsResponse {
    #[serde(default)]
    pub data: OmnichannelDraftListResponse,
}

impl EspOmnichannelDraftsResponse {
    pub fn builder() -> EspOmnichannelDraftsResponseBuilder {
        <EspOmnichannelDraftsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspOmnichannelDraftsResponseBuilder {
    data: Option<OmnichannelDraftListResponse>,
}

impl EspOmnichannelDraftsResponseBuilder {
    pub fn data(mut self, value: OmnichannelDraftListResponse) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspOmnichannelDraftsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](EspOmnichannelDraftsResponseBuilder::data)
    pub fn build(self) -> Result<EspOmnichannelDraftsResponse, BuildError> {
        Ok(EspOmnichannelDraftsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
