pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SendTestDelivery {
    /// Event type to send. Defaults to ping. Sending a real type delivers a payload with placeholder data, so use it to exercise your routing rather than your business logic.
    #[serde(rename = "eventType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<SendTestDeliveryEventType>,
}

impl SendTestDelivery {
    pub fn builder() -> SendTestDeliveryBuilder {
        <SendTestDeliveryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendTestDeliveryBuilder {
    event_type: Option<SendTestDeliveryEventType>,
}

impl SendTestDeliveryBuilder {
    pub fn event_type(mut self, value: SendTestDeliveryEventType) -> Self {
        self.event_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendTestDelivery`].
    pub fn build(self) -> Result<SendTestDelivery, BuildError> {
        Ok(SendTestDelivery {
            event_type: self.event_type,
        })
    }
}
