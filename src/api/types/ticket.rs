pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Ticket {
    #[serde(default)]
    pub id: String,
    /// The externalId you commissioned this ticket with, or null.
    #[serde(rename = "externalId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// What this ticket produces
    pub r#type: TicketType,
    /// Where the work is. `queued` is commissioned and not yet picked up, `in_production` is being built or reworked, `in_review` is yours to approve or send back, `scheduled` is approved and handed to your ESP, `sent` is confirmed out, `delivered` is handed over with nothing left to send, `missed` means the date passed without shipping.
    #[serde(default)]
    pub status: TicketStatus,
    /// True when the work is waiting on you for something other than review -- an asset, an answer, an approval elsewhere. The status does not move while a ticket is blocked, because handing the ball over is not the same as changing what stage the work is at.
    #[serde(default)]
    pub blocked: bool,
    /// What we are waiting on, when blocked is true. Null otherwise.
    #[serde(rename = "blockedReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The brief this ticket is being built from, as it was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brief: Option<String>,
    /// Which section a `section` ticket produces. Null on every other type.
    #[serde(rename = "sectionCategory")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section_category: Option<TicketSectionCategory>,
    /// The finished email, once it is yours. Null until a lead publishes the design -- and until then the template is not readable through GET /templates/{templateId} either, because work in progress is deliberately invisible while it is with our team. A non-null value here is the signal that the template endpoints will answer for it.
    #[serde(rename = "templateId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// The revision round currently open, counting from 1, or null when none is. Rounds are unlimited.
    #[serde(rename = "openRoundNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_round_number: Option<f64>,
    /// When we owe you a first design.
    #[serde(rename = "dueAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_at: Option<DateTime<FixedOffset>>,
    /// The send date, when this ticket is tied to one.
    #[serde(rename = "sendAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "createdAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "updatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<FixedOffset>>,
    /// The A/B test this send runs, or null when it is an ordinary send.
    #[serde(rename = "abTest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ab_test: Option<TicketAbTest>,
    /// The versions of this send that are yours to fetch, in slot order. Empty until a design has been published to you, and a single entry on a send that is not a test.
    #[serde(default)]
    pub variants: Vec<TicketVariant>,
}

impl Ticket {
    pub fn builder() -> TicketBuilder {
        <TicketBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketBuilder {
    id: Option<String>,
    external_id: Option<String>,
    r#type: Option<TicketType>,
    status: Option<TicketStatus>,
    blocked: Option<bool>,
    blocked_reason: Option<String>,
    title: Option<String>,
    brief: Option<String>,
    section_category: Option<TicketSectionCategory>,
    template_id: Option<String>,
    open_round_number: Option<f64>,
    due_at: Option<DateTime<FixedOffset>>,
    send_at: Option<DateTime<FixedOffset>>,
    created_at: Option<DateTime<FixedOffset>>,
    updated_at: Option<DateTime<FixedOffset>>,
    ab_test: Option<TicketAbTest>,
    variants: Option<Vec<TicketVariant>>,
}

impl TicketBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: TicketType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn status(mut self, value: TicketStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn blocked(mut self, value: bool) -> Self {
        self.blocked = Some(value);
        self
    }

    pub fn blocked_reason(mut self, value: impl Into<String>) -> Self {
        self.blocked_reason = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn brief(mut self, value: impl Into<String>) -> Self {
        self.brief = Some(value.into());
        self
    }

    pub fn section_category(mut self, value: TicketSectionCategory) -> Self {
        self.section_category = Some(value);
        self
    }

    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
        self
    }

    pub fn open_round_number(mut self, value: f64) -> Self {
        self.open_round_number = Some(value);
        self
    }

    pub fn due_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.due_at = Some(value);
        self
    }

    pub fn send_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.send_at = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn ab_test(mut self, value: TicketAbTest) -> Self {
        self.ab_test = Some(value);
        self
    }

    pub fn variants(mut self, value: Vec<TicketVariant>) -> Self {
        self.variants = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Ticket`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TicketBuilder::id)
    /// - [`r#type`](TicketBuilder::r#type)
    /// - [`status`](TicketBuilder::status)
    /// - [`blocked`](TicketBuilder::blocked)
    /// - [`variants`](TicketBuilder::variants)
    pub fn build(self) -> Result<Ticket, BuildError> {
        Ok(Ticket {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            external_id: self.external_id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            blocked: self
                .blocked
                .ok_or_else(|| BuildError::missing_field("blocked"))?,
            blocked_reason: self.blocked_reason,
            title: self.title,
            brief: self.brief,
            section_category: self.section_category,
            template_id: self.template_id,
            open_round_number: self.open_round_number,
            due_at: self.due_at,
            send_at: self.send_at,
            created_at: self.created_at,
            updated_at: self.updated_at,
            ab_test: self.ab_test,
            variants: self
                .variants
                .ok_or_else(|| BuildError::missing_field("variants"))?,
        })
    }
}
