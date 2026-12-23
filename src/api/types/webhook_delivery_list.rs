pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WebhookDeliveryList {
    #[serde(default)]
    pub data: Vec<WebhookDelivery>,
    /// Total deliveries recorded for this endpoint
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total: f64,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
}

impl WebhookDeliveryList {
    pub fn builder() -> WebhookDeliveryListBuilder {
        <WebhookDeliveryListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookDeliveryListBuilder {
    data: Option<Vec<WebhookDelivery>>,
    total: Option<f64>,
    has_more: Option<bool>,
}

impl WebhookDeliveryListBuilder {
    pub fn data(mut self, value: Vec<WebhookDelivery>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhookDeliveryList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WebhookDeliveryListBuilder::data)
    /// - [`total`](WebhookDeliveryListBuilder::total)
    /// - [`has_more`](WebhookDeliveryListBuilder::has_more)
    pub fn build(self) -> Result<WebhookDeliveryList, BuildError> {
        Ok(WebhookDeliveryList {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
        })
    }
}
