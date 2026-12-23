pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WebhookEndpointList {
    #[serde(default)]
    pub data: Vec<WebhookEndpoint>,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total: f64,
}

impl WebhookEndpointList {
    pub fn builder() -> WebhookEndpointListBuilder {
        <WebhookEndpointListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookEndpointListBuilder {
    data: Option<Vec<WebhookEndpoint>>,
    total: Option<f64>,
}

impl WebhookEndpointListBuilder {
    pub fn data(mut self, value: Vec<WebhookEndpoint>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhookEndpointList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WebhookEndpointListBuilder::data)
    /// - [`total`](WebhookEndpointListBuilder::total)
    pub fn build(self) -> Result<WebhookEndpointList, BuildError> {
        Ok(WebhookEndpointList {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
        })
    }
}
