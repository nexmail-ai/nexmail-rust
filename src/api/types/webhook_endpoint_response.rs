pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookEndpointResponse {
    pub data: WebhookEndpoint,
}

impl WebhookEndpointResponse {
    pub fn builder() -> WebhookEndpointResponseBuilder {
        <WebhookEndpointResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookEndpointResponseBuilder {
    data: Option<WebhookEndpoint>,
}

impl WebhookEndpointResponseBuilder {
    pub fn data(mut self, value: WebhookEndpoint) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhookEndpointResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WebhookEndpointResponseBuilder::data)
    pub fn build(self) -> Result<WebhookEndpointResponse, BuildError> {
        Ok(WebhookEndpointResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
