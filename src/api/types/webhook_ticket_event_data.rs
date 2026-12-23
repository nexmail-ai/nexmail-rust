pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookTicketEventData {
    /// The commission this event is about
    #[serde(rename = "ticketId")]
    #[serde(default)]
    pub ticket_id: String,
    /// What the ticket produces
    pub r#type: WebhookTicketEventDataType,
    /// Where the work is, as the tickets resource reports it. Read from the same projection, so a webhook and a subsequent GET cannot disagree about one ticket.
    #[serde(default)]
    pub status: WebhookTicketEventDataStatus,
    /// What the status was immediately before this event, on the events where it moved. Absent where it did not: an approval and a block hand the ball over without changing what stage the work is at, so nothing here means the stage is unchanged rather than meaning nothing.
    #[serde(rename = "previousStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_status: Option<WebhookTicketEventDataPreviousStatus>,
    /// The design, once it is yours. Null until a lead publishes it -- and until then the template is not fetchable either, so a non-null value here is the signal that GET /templates/{templateId} will answer. Production attaches a document long before that, so most events on a ticket still being built carry null: the id is being withheld, not missing.
    #[serde(rename = "templateId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// Which revision round this belongs to, on the events that have one.
    #[serde(rename = "roundNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub round_number: Option<f64>,
    /// What production is waiting on. Only on ticket.blocked -- every other event's reason is an internal note that was not written to be read by you.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// When the email is due to go out, where the ticket is tied to a send.
    #[serde(rename = "sendAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub send_at: Option<DateTime<FixedOffset>>,
    /// When your ESP confirmed it went out.
    #[serde(rename = "sentAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub sent_at: Option<DateTime<FixedOffset>>,
}

impl WebhookTicketEventData {
    pub fn builder() -> WebhookTicketEventDataBuilder {
        <WebhookTicketEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookTicketEventDataBuilder {
    ticket_id: Option<String>,
    r#type: Option<WebhookTicketEventDataType>,
    status: Option<WebhookTicketEventDataStatus>,
    previous_status: Option<WebhookTicketEventDataPreviousStatus>,
    template_id: Option<String>,
    round_number: Option<f64>,
    reason: Option<String>,
    send_at: Option<DateTime<FixedOffset>>,
    sent_at: Option<DateTime<FixedOffset>>,
}

impl WebhookTicketEventDataBuilder {
    pub fn ticket_id(mut self, value: impl Into<String>) -> Self {
        self.ticket_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WebhookTicketEventDataType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn status(mut self, value: WebhookTicketEventDataStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn previous_status(mut self, value: WebhookTicketEventDataPreviousStatus) -> Self {
        self.previous_status = Some(value);
        self
    }

    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
        self
    }

    pub fn round_number(mut self, value: f64) -> Self {
        self.round_number = Some(value);
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn send_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.send_at = Some(value);
        self
    }

    pub fn sent_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.sent_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhookTicketEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ticket_id`](WebhookTicketEventDataBuilder::ticket_id)
    /// - [`r#type`](WebhookTicketEventDataBuilder::r#type)
    /// - [`status`](WebhookTicketEventDataBuilder::status)
    pub fn build(self) -> Result<WebhookTicketEventData, BuildError> {
        Ok(WebhookTicketEventData {
            ticket_id: self
                .ticket_id
                .ok_or_else(|| BuildError::missing_field("ticket_id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            previous_status: self.previous_status,
            template_id: self.template_id,
            round_number: self.round_number,
            reason: self.reason,
            send_at: self.send_at,
            sent_at: self.sent_at,
        })
    }
}
