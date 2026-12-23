pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TemplateSummary {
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
}

impl TemplateSummary {
    pub fn builder() -> TemplateSummaryBuilder {
        <TemplateSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TemplateSummaryBuilder {
    id: Option<String>,
    name: Option<String>,
    subject: Option<String>,
    preview_text: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
    updated_at: Option<DateTime<FixedOffset>>,
    screenshot_url: Option<String>,
}

impl TemplateSummaryBuilder {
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

    /// Consumes the builder and constructs a [`TemplateSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TemplateSummaryBuilder::id)
    pub fn build(self) -> Result<TemplateSummary, BuildError> {
        Ok(TemplateSummary {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name,
            subject: self.subject,
            preview_text: self.preview_text,
            created_at: self.created_at,
            updated_at: self.updated_at,
            screenshot_url: self.screenshot_url,
        })
    }
}
