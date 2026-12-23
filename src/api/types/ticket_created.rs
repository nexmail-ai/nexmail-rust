pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TicketCreated {
    /// Use this to poll the ticket or match the ticket.* webhooks
    #[serde(rename = "ticketId")]
    #[serde(default)]
    pub ticket_id: String,
    pub r#type: TicketCreatedType,
    #[serde(default)]
    pub status: TicketCreatedStatus,
    /// Always null on creation. Present here so the shape matches the ticket resource.
    #[serde(rename = "templateId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    #[serde(rename = "dueAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_at: Option<DateTime<FixedOffset>>,
}

impl TicketCreated {
    pub fn builder() -> TicketCreatedBuilder {
        <TicketCreatedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketCreatedBuilder {
    ticket_id: Option<String>,
    r#type: Option<TicketCreatedType>,
    status: Option<TicketCreatedStatus>,
    template_id: Option<String>,
    due_at: Option<DateTime<FixedOffset>>,
}

impl TicketCreatedBuilder {
    pub fn ticket_id(mut self, value: impl Into<String>) -> Self {
        self.ticket_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: TicketCreatedType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn status(mut self, value: TicketCreatedStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
        self
    }

    pub fn due_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.due_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TicketCreated`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ticket_id`](TicketCreatedBuilder::ticket_id)
    /// - [`r#type`](TicketCreatedBuilder::r#type)
    /// - [`status`](TicketCreatedBuilder::status)
    pub fn build(self) -> Result<TicketCreated, BuildError> {
        Ok(TicketCreated {
            ticket_id: self
                .ticket_id
                .ok_or_else(|| BuildError::missing_field("ticket_id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            template_id: self.template_id,
            due_at: self.due_at,
        })
    }
}
