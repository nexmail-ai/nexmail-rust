pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GenerateTemplate {
    /// Design brief for the email. This is what a designer works from, so specifics earn their place: the offer, the audience, the products, the tone, anything that has to appear and anything that must not. There is no conversation on this endpoint -- a question we cannot answer from the brief and the brand becomes a note on the ticket. At most 20,000 characters including the subject, preview text and product ids, which are added to it; a longer brief is refused with 400 and never cut.
    #[serde(default)]
    pub prompt: String,
    /// Short label for the commission, as it appears on our queue and in notifications. Omit and one is taken from the opening line of the prompt. It names the work rather than the finished design, which is named as it is built.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Subject line you want on the finished email. Carried into the brief as an instruction rather than written onto a draft up front, because nothing exists to write it onto until the work is built.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Inbox preview text you want on the finished email. Same handling as subject.
    #[serde(rename = "previewText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    /// Accepted and ignored. Design ambition and the live-text against screenshot mix are now decided by the producer from the brand's package and the brief, which is more than this request carries, so a mode set here would override a better-informed choice. Ask for what you want in the prompt instead.
    #[serde(rename = "creativeMode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creative_mode: Option<GenerateTemplateCreativeMode>,
    /// Product variant ids to feature as imagery and merge data. These are the variant ids from the products endpoints, not product ids -- a variant is what carries the price and the image the email renders. Ids that do not belong to this brand are rejected.
    #[serde(rename = "attachedProductIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attached_product_ids: Option<Vec<String>>,
    /// Accepted and ignored. It chose between building around an unresolvable reference and ending the turn with a question, and neither happens now: the brief goes to a producer, and anything that cannot be settled from it and the brand package is raised on the ticket rather than ending the work. Watch blocked and blockedReason on the ticket for that. Passing attachedProductIds still avoids the situation entirely.
    #[serde(rename = "onUnresolved")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_unresolved: Option<GenerateTemplateOnUnresolved>,
    /// Your own id for this commission, unique per brand. Send it and a retry is safe: a commission with an externalId this brand already has returns that ticket instead of opening another, whatever its state, and the rest of the body is ignored. Look a ticket up by it with GET /v1/public/brands/{clientId}/tickets?externalId=.
    #[serde(rename = "externalId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
}

impl GenerateTemplate {
    pub fn builder() -> GenerateTemplateBuilder {
        <GenerateTemplateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GenerateTemplateBuilder {
    prompt: Option<String>,
    name: Option<String>,
    subject: Option<String>,
    preview_text: Option<String>,
    creative_mode: Option<GenerateTemplateCreativeMode>,
    attached_product_ids: Option<Vec<String>>,
    on_unresolved: Option<GenerateTemplateOnUnresolved>,
    external_id: Option<String>,
}

impl GenerateTemplateBuilder {
    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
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

    pub fn creative_mode(mut self, value: GenerateTemplateCreativeMode) -> Self {
        self.creative_mode = Some(value);
        self
    }

    pub fn attached_product_ids(mut self, value: Vec<String>) -> Self {
        self.attached_product_ids = Some(value);
        self
    }

    pub fn on_unresolved(mut self, value: GenerateTemplateOnUnresolved) -> Self {
        self.on_unresolved = Some(value);
        self
    }

    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GenerateTemplate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](GenerateTemplateBuilder::prompt)
    pub fn build(self) -> Result<GenerateTemplate, BuildError> {
        Ok(GenerateTemplate {
            prompt: self
                .prompt
                .ok_or_else(|| BuildError::missing_field("prompt"))?,
            name: self.name,
            subject: self.subject,
            preview_text: self.preview_text,
            creative_mode: self.creative_mode,
            attached_product_ids: self.attached_product_ids,
            on_unresolved: self.on_unresolved,
            external_id: self.external_id,
        })
    }
}
