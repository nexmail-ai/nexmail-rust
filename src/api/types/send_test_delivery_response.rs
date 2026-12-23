pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SendTestDeliveryResponse {
    /// How many deliveries were queued
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub queued: f64,
}

impl SendTestDeliveryResponse {
    pub fn builder() -> SendTestDeliveryResponseBuilder {
        <SendTestDeliveryResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendTestDeliveryResponseBuilder {
    queued: Option<f64>,
}

impl SendTestDeliveryResponseBuilder {
    pub fn queued(mut self, value: f64) -> Self {
        self.queued = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendTestDeliveryResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`queued`](SendTestDeliveryResponseBuilder::queued)
    pub fn build(self) -> Result<SendTestDeliveryResponse, BuildError> {
        Ok(SendTestDeliveryResponse {
            queued: self
                .queued
                .ok_or_else(|| BuildError::missing_field("queued"))?,
        })
    }
}
