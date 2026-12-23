pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateTicket {
    /// What to make, in your own words. This is the brief a designer works from, so specifics earn their place: the offer, the audience, the products, the tone, anything that has to appear and anything that must not. There is no conversation on this endpoint -- a question we cannot answer from the brief and the brand becomes a note on the ticket. At most 20,000 characters including the subject, preview text and product ids, which are added to it; a longer brief is refused with 400 and never cut.
    #[serde(default)]
    pub prompt: String,
    /// What to produce. `email` is a whole campaign email; `section` is one reusable block for the brand library and needs sectionCategory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CreateTicketType>,
    /// Short label for the ticket, as it appears on the queue and in notifications. Omit and one is taken from the opening line of the prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Subject line you want on the finished email. Carried into the brief as an instruction rather than written onto the design up front, because nothing exists to write it onto until the work is built.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Inbox preview text you want on the finished email. Same handling as subject.
    #[serde(rename = "previewText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    /// Product variant ids to feature. These are the variant ids from the products endpoints, not product ids -- a variant is what carries the price and the image. Ids that do not belong to this brand are rejected rather than dropped.
    #[serde(rename = "attachedProductIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attached_product_ids: Option<Vec<String>>,
    /// Which section a `section` ticket produces. Required there, ignored on every other type.
    #[serde(rename = "sectionCategory")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section_category: Option<CreateTicketSectionCategory>,
    /// When you need it by, as an ISO 8601 timestamp. Omit and a date is derived from the engagement's working calendar. This is a request, not a guarantee: it sets the internal commitment the queue is ordered by.
    #[serde(rename = "dueAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub due_at: Option<DateTime<FixedOffset>>,
    /// Run this send as an A/B test. Refused on a brand whose email platform cannot send an A/B campaign, and on a brand whose managed work is free rather than contracted; both come back as 400 with the reason. Only an email ticket can be a test.
    #[serde(rename = "abTest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ab_test: Option<TicketAbTestRequest>,
    /// Your own id for this commission, unique per brand. Send it and a retry is safe: a commission with an externalId this brand already has returns that ticket instead of opening another, whatever its state, and the rest of the body is ignored. Look a ticket up by it with GET /tickets?externalId=.
    #[serde(rename = "externalId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
}

impl CreateTicket {
    pub fn builder() -> CreateTicketBuilder {
        <CreateTicketBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateTicketBuilder {
    prompt: Option<String>,
    r#type: Option<CreateTicketType>,
    title: Option<String>,
    subject: Option<String>,
    preview_text: Option<String>,
    attached_product_ids: Option<Vec<String>>,
    section_category: Option<CreateTicketSectionCategory>,
    due_at: Option<DateTime<FixedOffset>>,
    ab_test: Option<TicketAbTestRequest>,
    external_id: Option<String>,
}

impl CreateTicketBuilder {
    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: CreateTicketType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn preview_text(mut self, value: impl Into<String>) -> Self {
        self.preview_text = Some(value.into());
        self
    }

    pub fn attached_product_ids(mut self, value: Vec<String>) -> Self {
        self.attached_product_ids = Some(value);
        self
    }

    pub fn section_category(mut self, value: CreateTicketSectionCategory) -> Self {
        self.section_category = Some(value);
        self
    }

    pub fn due_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.due_at = Some(value);
        self
    }

    pub fn ab_test(mut self, value: TicketAbTestRequest) -> Self {
        self.ab_test = Some(value);
        self
    }

    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateTicket`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](CreateTicketBuilder::prompt)
    pub fn build(self) -> Result<CreateTicket, BuildError> {
        Ok(CreateTicket {
            prompt: self
                .prompt
                .ok_or_else(|| BuildError::missing_field("prompt"))?,
            r#type: self.r#type,
            title: self.title,
            subject: self.subject,
            preview_text: self.preview_text,
            attached_product_ids: self.attached_product_ids,
            section_category: self.section_category,
            due_at: self.due_at,
            ab_test: self.ab_test,
            external_id: self.external_id,
        })
    }
}
