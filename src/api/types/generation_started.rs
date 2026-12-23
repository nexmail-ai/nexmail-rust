pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GenerationStarted {
    /// The design document, when there is one. Always null on generation: a commission has no document until production attaches one, and that document is ours until a lead publishes it, so reporting an id here would hand you one that GET /templates/{templateId} answers 404 for. The edit route echoes back the template you named, which by definition has been published to you. Either way the ticket is what reports a templateId as soon as one is yours: GET /v1/public/brands/{clientId}/tickets/{ticketId}.
    #[serde(rename = "templateId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// Correlation id, now equal to ticketId. Kept so an integration that stored it and matched incoming webhooks against it keeps working: the ticket.* events carry this same value as their ticketId. There is no generation left to correlate, so read ticketId on anything new -- this field only ever repeats it.
    #[serde(rename = "generationId")]
    #[serde(default)]
    pub generation_id: String,
    /// The commission this request opened. Poll GET /v1/public/brands/{clientId}/tickets/{ticketId} with it, or match it against the ticket.* webhooks.
    #[serde(rename = "ticketId")]
    #[serde(default)]
    pub ticket_id: String,
    /// The ticket state as of this response. See the tickets resource for what each one means.
    #[serde(default)]
    pub status: GenerationStartedStatus,
}

impl GenerationStarted {
    pub fn builder() -> GenerationStartedBuilder {
        <GenerationStartedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GenerationStartedBuilder {
    template_id: Option<String>,
    generation_id: Option<String>,
    ticket_id: Option<String>,
    status: Option<GenerationStartedStatus>,
}

impl GenerationStartedBuilder {
    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
        self
    }

    pub fn generation_id(mut self, value: impl Into<String>) -> Self {
        self.generation_id = Some(value.into());
        self
    }

    pub fn ticket_id(mut self, value: impl Into<String>) -> Self {
        self.ticket_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: GenerationStartedStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GenerationStarted`].
    /// This method will fail if any of the following fields are not set:
    /// - [`generation_id`](GenerationStartedBuilder::generation_id)
    /// - [`ticket_id`](GenerationStartedBuilder::ticket_id)
    /// - [`status`](GenerationStartedBuilder::status)
    pub fn build(self) -> Result<GenerationStarted, BuildError> {
        Ok(GenerationStarted {
            template_id: self.template_id,
            generation_id: self
                .generation_id
                .ok_or_else(|| BuildError::missing_field("generation_id"))?,
            ticket_id: self
                .ticket_id
                .ok_or_else(|| BuildError::missing_field("ticket_id"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
