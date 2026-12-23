pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookEventEnvelope {
    /// Stable across retries AND across every endpoint receiving this event. It is the dedup key: a delivery that arrives twice carries the same id both times, so record it and ignore a repeat rather than acting on the work twice.
    #[serde(default)]
    pub id: String,
    /// Which event this is
    pub r#type: WebhookEventEnvelopeType,
    /// When the event was raised, not when it was sent
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// The organization the event belongs to
    #[serde(rename = "organizationId")]
    #[serde(default)]
    pub organization_id: String,
    /// The brand, or null for an event that is not brand-scoped
    #[serde(rename = "clientId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// The event body. Its shape is decided by `type` -- see PublicWebhookTicketEventDto for every ticket.* event, PublicWebhookMessageEventDto for every message.* event, and the Webhooks section of this document for the rest.
    #[serde(default)]
    pub data: HashMap<String, serde_json::Value>,
}

impl WebhookEventEnvelope {
    pub fn builder() -> WebhookEventEnvelopeBuilder {
        <WebhookEventEnvelopeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookEventEnvelopeBuilder {
    id: Option<String>,
    r#type: Option<WebhookEventEnvelopeType>,
    created_at: Option<DateTime<FixedOffset>>,
    organization_id: Option<String>,
    client_id: Option<String>,
    data: Option<HashMap<String, serde_json::Value>>,
}

impl WebhookEventEnvelopeBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WebhookEventEnvelopeType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn organization_id(mut self, value: impl Into<String>) -> Self {
        self.organization_id = Some(value.into());
        self
    }

    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    pub fn data(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhookEventEnvelope`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WebhookEventEnvelopeBuilder::id)
    /// - [`r#type`](WebhookEventEnvelopeBuilder::r#type)
    /// - [`created_at`](WebhookEventEnvelopeBuilder::created_at)
    /// - [`organization_id`](WebhookEventEnvelopeBuilder::organization_id)
    /// - [`data`](WebhookEventEnvelopeBuilder::data)
    pub fn build(self) -> Result<WebhookEventEnvelope, BuildError> {
        Ok(WebhookEventEnvelope {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            organization_id: self
                .organization_id
                .ok_or_else(|| BuildError::missing_field("organization_id"))?,
            client_id: self.client_id,
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
