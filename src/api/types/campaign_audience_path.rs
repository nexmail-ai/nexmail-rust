pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CampaignAudiencePath {
    /// Label for this path in the ESP (defaults to 'Audience N')
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Audience IDs this path sends to
    #[serde(rename = "includeAudienceIds")]
    #[serde(default)]
    pub include_audience_ids: Vec<String>,
    /// Audience IDs excluded from this path
    #[serde(rename = "excludeAudienceIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_audience_ids: Option<Vec<String>>,
    /// nexmail template this path's email is built from. Defaults to the request's templateId. Must belong to the same brand.
    #[serde(rename = "templateId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// Subject line for this path's email. Defaults to the path template's subject line, else the request's subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Preview text for this path's email. Defaults to the path template's preview text, else the request's previewText.
    #[serde(rename = "previewText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
}

impl CampaignAudiencePath {
    pub fn builder() -> CampaignAudiencePathBuilder {
        <CampaignAudiencePathBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignAudiencePathBuilder {
    name: Option<String>,
    include_audience_ids: Option<Vec<String>>,
    exclude_audience_ids: Option<Vec<String>>,
    template_id: Option<String>,
    subject: Option<String>,
    preview_text: Option<String>,
}

impl CampaignAudiencePathBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn include_audience_ids(mut self, value: Vec<String>) -> Self {
        self.include_audience_ids = Some(value);
        self
    }

    pub fn exclude_audience_ids(mut self, value: Vec<String>) -> Self {
        self.exclude_audience_ids = Some(value);
        self
    }

    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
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

    /// Consumes the builder and constructs a [`CampaignAudiencePath`].
    /// This method will fail if any of the following fields are not set:
    /// - [`include_audience_ids`](CampaignAudiencePathBuilder::include_audience_ids)
    pub fn build(self) -> Result<CampaignAudiencePath, BuildError> {
        Ok(CampaignAudiencePath {
            name: self.name,
            include_audience_ids: self
                .include_audience_ids
                .ok_or_else(|| BuildError::missing_field("include_audience_ids"))?,
            exclude_audience_ids: self.exclude_audience_ids,
            template_id: self.template_id,
            subject: self.subject,
            preview_text: self.preview_text,
        })
    }
}
