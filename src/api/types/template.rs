pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Template {
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(rename = "previewText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    #[serde(rename = "createdAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "updatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<FixedOffset>>,
    /// Rendered preview image
    #[serde(rename = "screenshotUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshot_url: Option<String>,
    /// Compiled, email-client-ready HTML. Null until the template has been compiled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Where the most recent generation or edit got to. Poll on this rather than on html: generating means a turn is still running and html is expected; ready means html is present and the email is fetchable; needs_input means the turn ended deliberately without an email because the agent needs something from you, and no amount of further polling will change that; failed means the turn errored. Subject and preview text can be populated in every one of these states, so their presence is not a completion signal.
    #[serde(default)]
    pub status: TemplateStatus,
    /// Why the generation stopped, when status is needs_input or failed. For needs_input this is the question the agent asked; answer it by POSTing to the edit endpoint on this same template, which replays the earlier turns to the agent so your reply reads as one. Null otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Machine-readable form of error, for branching without matching on prose. clarification_required pairs with status needs_input: the turn stopped deliberately and the message is the question to answer. generation_failed pairs with status failed: the turn errored. Null whenever error is null.
    #[serde(rename = "errorCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<TemplateErrorCode>,
    /// Gaps the agent designed around instead of stopping on, when onUnresolved was best_effort. An email with warnings is complete and sendable, but something the brief named is not in it -- typically a product absent from the catalog. Empty on a clean generation. Worth reading even when status is ready: this is the only place a shortfall is visible, since the finished email looks no different for having been built around one.
    #[serde(default)]
    pub warnings: Vec<TemplateWarning>,
}

impl Template {
    pub fn builder() -> TemplateBuilder {
        <TemplateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TemplateBuilder {
    id: Option<String>,
    name: Option<String>,
    subject: Option<String>,
    preview_text: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
    updated_at: Option<DateTime<FixedOffset>>,
    screenshot_url: Option<String>,
    html: Option<String>,
    status: Option<TemplateStatus>,
    error: Option<String>,
    error_code: Option<TemplateErrorCode>,
    warnings: Option<Vec<TemplateWarning>>,
}

impl TemplateBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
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

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn screenshot_url(mut self, value: impl Into<String>) -> Self {
        self.screenshot_url = Some(value.into());
        self
    }

    pub fn html(mut self, value: impl Into<String>) -> Self {
        self.html = Some(value.into());
        self
    }

    pub fn status(mut self, value: TemplateStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn error_code(mut self, value: TemplateErrorCode) -> Self {
        self.error_code = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<TemplateWarning>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Template`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TemplateBuilder::id)
    /// - [`status`](TemplateBuilder::status)
    /// - [`warnings`](TemplateBuilder::warnings)
    pub fn build(self) -> Result<Template, BuildError> {
        Ok(Template {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name,
            subject: self.subject,
            preview_text: self.preview_text,
            created_at: self.created_at,
            updated_at: self.updated_at,
            screenshot_url: self.screenshot_url,
            html: self.html,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            error: self.error,
            error_code: self.error_code,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
