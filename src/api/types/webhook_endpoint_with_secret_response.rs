pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookEndpointWithSecretResponse {
    pub data: WebhookEndpointWithSecret,
}

impl WebhookEndpointWithSecretResponse {
    pub fn builder() -> WebhookEndpointWithSecretResponseBuilder {
        <WebhookEndpointWithSecretResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookEndpointWithSecretResponseBuilder {
    data: Option<WebhookEndpointWithSecret>,
}

impl WebhookEndpointWithSecretResponseBuilder {
    pub fn data(mut self, value: WebhookEndpointWithSecret) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhookEndpointWithSecretResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WebhookEndpointWithSecretResponseBuilder::data)
    pub fn build(self) -> Result<WebhookEndpointWithSecretResponse, BuildError> {
        Ok(WebhookEndpointWithSecretResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
