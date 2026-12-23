pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EspIntegrationsResponse {
    #[serde(default)]
    pub data: EspIntegrations,
}

impl EspIntegrationsResponse {
    pub fn builder() -> EspIntegrationsResponseBuilder {
        <EspIntegrationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspIntegrationsResponseBuilder {
    data: Option<EspIntegrations>,
}

impl EspIntegrationsResponseBuilder {
    pub fn data(mut self, value: EspIntegrations) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspIntegrationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](EspIntegrationsResponseBuilder::data)
    pub fn build(self) -> Result<EspIntegrationsResponse, BuildError> {
        Ok(EspIntegrationsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
