pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EspAudiencesResponse {
    #[serde(default)]
    pub data: EspAudiences,
}

impl EspAudiencesResponse {
    pub fn builder() -> EspAudiencesResponseBuilder {
        <EspAudiencesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspAudiencesResponseBuilder {
    data: Option<EspAudiences>,
}

impl EspAudiencesResponseBuilder {
    pub fn data(mut self, value: EspAudiences) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspAudiencesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](EspAudiencesResponseBuilder::data)
    pub fn build(self) -> Result<EspAudiencesResponse, BuildError> {
        Ok(EspAudiencesResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
