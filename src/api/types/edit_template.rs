pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EditTemplate {
    /// What should change about the design, in plain language. Name the target explicitly ("the hero headline", "the second product block"). This is the whole instruction: it opens a revision round on the commission the design came from, so anything you want changed belongs in this text rather than in the fields below.
    #[serde(default)]
    pub prompt: String,
    /// Accepted and ignored. A revision round carries one instruction; ask for the rename in the prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Accepted and ignored. Ask for the subject you want in the prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Accepted and ignored. Same as subject.
    #[serde(rename = "previewText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    /// Accepted and ignored, and no longer checked against your catalog -- a value that decides nothing should not be able to fail the request. Name the product you want in the prompt. When the change is large enough to be new work, commission it at POST /v1/public/brands/{clientId}/tickets, where attachedProductIds is read.
    #[serde(rename = "attachedProductIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attached_product_ids: Option<Vec<String>>,
    /// Accepted and ignored. Same as on generation.
    #[serde(rename = "onUnresolved")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_unresolved: Option<EditTemplateOnUnresolved>,
}

impl EditTemplate {
    pub fn builder() -> EditTemplateBuilder {
        <EditTemplateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EditTemplateBuilder {
    prompt: Option<String>,
    name: Option<String>,
    subject: Option<String>,
    preview_text: Option<String>,
    attached_product_ids: Option<Vec<String>>,
    on_unresolved: Option<EditTemplateOnUnresolved>,
}

impl EditTemplateBuilder {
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

    pub fn attached_product_ids(mut self, value: Vec<String>) -> Self {
        self.attached_product_ids = Some(value);
        self
    }

    pub fn on_unresolved(mut self, value: EditTemplateOnUnresolved) -> Self {
        self.on_unresolved = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EditTemplate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](EditTemplateBuilder::prompt)
    pub fn build(self) -> Result<EditTemplate, BuildError> {
        Ok(EditTemplate {
            prompt: self
                .prompt
                .ok_or_else(|| BuildError::missing_field("prompt"))?,
            name: self.name,
            subject: self.subject,
            preview_text: self.preview_text,
            attached_product_ids: self.attached_product_ids,
            on_unresolved: self.on_unresolved,
        })
    }
}
