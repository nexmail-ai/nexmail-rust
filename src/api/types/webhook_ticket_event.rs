pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookTicketEvent {
    /// Stable across retries. Your dedup key.
    #[serde(default)]
    pub id: String,
    /// Which moment this is. Every change to a ticket's public status is announced: the named types cover the moments worth a name, and anything else that moves the status arrives as ticket.status_changed.
    pub r#type: WebhookTicketEventType,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(rename = "organizationId")]
    #[serde(default)]
    pub organization_id: String,
    /// The brand. Never null on a ticket event, which is always brand-scoped.
    #[serde(rename = "clientId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    pub data: WebhookTicketEventData,
}

impl WebhookTicketEvent {
    pub fn builder() -> WebhookTicketEventBuilder {
        <WebhookTicketEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookTicketEventBuilder {
    id: Option<String>,
    r#type: Option<WebhookTicketEventType>,
    created_at: Option<DateTime<FixedOffset>>,
    organization_id: Option<String>,
    client_id: Option<String>,
    data: Option<WebhookTicketEventData>,
}

impl WebhookTicketEventBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WebhookTicketEventType) -> Self {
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

    pub fn data(mut self, value: WebhookTicketEventData) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhookTicketEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WebhookTicketEventBuilder::id)
    /// - [`r#type`](WebhookTicketEventBuilder::r#type)
    /// - [`created_at`](WebhookTicketEventBuilder::created_at)
    /// - [`organization_id`](WebhookTicketEventBuilder::organization_id)
    /// - [`data`](WebhookTicketEventBuilder::data)
    pub fn build(self) -> Result<WebhookTicketEvent, BuildError> {
        Ok(WebhookTicketEvent {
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
