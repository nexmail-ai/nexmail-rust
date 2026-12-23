pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EspCampaignResponse {
    #[serde(default)]
    pub data: EspCampaignResult,
}

impl EspCampaignResponse {
    pub fn builder() -> EspCampaignResponseBuilder {
        <EspCampaignResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspCampaignResponseBuilder {
    data: Option<EspCampaignResult>,
}

impl EspCampaignResponseBuilder {
    pub fn data(mut self, value: EspCampaignResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspCampaignResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](EspCampaignResponseBuilder::data)
    pub fn build(self) -> Result<EspCampaignResponse, BuildError> {
        Ok(EspCampaignResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
