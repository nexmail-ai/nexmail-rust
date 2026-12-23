pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookDelivery {
    #[serde(default)]
    pub id: String,
    /// Stable across retries. Use it to deduplicate on your side.
    #[serde(rename = "eventId")]
    #[serde(default)]
    pub event_id: String,
    #[serde(rename = "eventType")]
    #[serde(default)]
    pub event_type: String,
    #[serde(default)]
    pub status: WebhookDeliveryStatus,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub attempts: f64,
    #[serde(rename = "responseStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<f64>,
    #[serde(rename = "errorMessage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    #[serde(rename = "nextAttemptAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_attempt_at: Option<String>,
    #[serde(rename = "deliveredAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivered_at: Option<String>,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    pub created_at: String,
}

impl WebhookDelivery {
    pub fn builder() -> WebhookDeliveryBuilder {
        <WebhookDeliveryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookDeliveryBuilder {
    id: Option<String>,
    event_id: Option<String>,
    event_type: Option<String>,
    status: Option<WebhookDeliveryStatus>,
    attempts: Option<f64>,
    response_status: Option<f64>,
    error_message: Option<String>,
    next_attempt_at: Option<String>,
    delivered_at: Option<String>,
    created_at: Option<String>,
}

impl WebhookDeliveryBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn event_id(mut self, value: impl Into<String>) -> Self {
        self.event_id = Some(value.into());
        self
    }

    pub fn event_type(mut self, value: impl Into<String>) -> Self {
        self.event_type = Some(value.into());
        self
    }

    pub fn status(mut self, value: WebhookDeliveryStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn attempts(mut self, value: f64) -> Self {
        self.attempts = Some(value);
        self
    }

    pub fn response_status(mut self, value: f64) -> Self {
        self.response_status = Some(value);
        self
    }

    pub fn error_message(mut self, value: impl Into<String>) -> Self {
        self.error_message = Some(value.into());
        self
    }

    pub fn next_attempt_at(mut self, value: impl Into<String>) -> Self {
        self.next_attempt_at = Some(value.into());
        self
    }

    pub fn delivered_at(mut self, value: impl Into<String>) -> Self {
        self.delivered_at = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebhookDelivery`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WebhookDeliveryBuilder::id)
    /// - [`event_id`](WebhookDeliveryBuilder::event_id)
    /// - [`event_type`](WebhookDeliveryBuilder::event_type)
    /// - [`status`](WebhookDeliveryBuilder::status)
    /// - [`attempts`](WebhookDeliveryBuilder::attempts)
    /// - [`created_at`](WebhookDeliveryBuilder::created_at)
    pub fn build(self) -> Result<WebhookDelivery, BuildError> {
        Ok(WebhookDelivery {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            event_id: self
                .event_id
                .ok_or_else(|| BuildError::missing_field("event_id"))?,
            event_type: self
                .event_type
                .ok_or_else(|| BuildError::missing_field("event_type"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            attempts: self
                .attempts
                .ok_or_else(|| BuildError::missing_field("attempts"))?,
            response_status: self.response_status,
            error_message: self.error_message,
            next_attempt_at: self.next_attempt_at,
            delivered_at: self.delivered_at,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
        })
    }
}
