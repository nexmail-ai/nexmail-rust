pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EspIntegrations {
    /// Whether any ESP is connected for this brand
    #[serde(default)]
    pub connected: bool,
    /// Connected providers; first is default
    #[serde(default)]
    pub providers: Vec<EspProvider>,
}

impl EspIntegrations {
    pub fn builder() -> EspIntegrationsBuilder {
        <EspIntegrationsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspIntegrationsBuilder {
    connected: Option<bool>,
    providers: Option<Vec<EspProvider>>,
}

impl EspIntegrationsBuilder {
    pub fn connected(mut self, value: bool) -> Self {
        self.connected = Some(value);
        self
    }

    pub fn providers(mut self, value: Vec<EspProvider>) -> Self {
        self.providers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspIntegrations`].
    /// This method will fail if any of the following fields are not set:
    /// - [`connected`](EspIntegrationsBuilder::connected)
    /// - [`providers`](EspIntegrationsBuilder::providers)
    pub fn build(self) -> Result<EspIntegrations, BuildError> {
        Ok(EspIntegrations {
            connected: self
                .connected
                .ok_or_else(|| BuildError::missing_field("connected"))?,
            providers: self
                .providers
                .ok_or_else(|| BuildError::missing_field("providers"))?,
        })
    }
}
