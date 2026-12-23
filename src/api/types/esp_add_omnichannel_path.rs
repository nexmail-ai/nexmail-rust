pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EspAddOmnichannelPath {
    /// ESP provider. If omitted, uses the first connected ESP.
    #[serde(rename = "espProvider")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub esp_provider: Option<String>,
    /// nexmail template for this email
    #[serde(rename = "templateId")]
    #[serde(default)]
    pub template_id: String,
    /// Path label in the ESP; defaults to the template's name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Defaults to the template's subject line
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Defaults to the template's preview text
    #[serde(rename = "previewText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    /// Audience IDs this email sends to
    #[serde(rename = "includeAudienceIds")]
    #[serde(default)]
    pub include_audience_ids: Vec<String>,
    #[serde(rename = "excludeAudienceIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_audience_ids: Option<Vec<String>>,
    #[serde(rename = "editorType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor_type: Option<EspAddOmnichannelPathEditorType>,
    /// When 'auto', a minimal live unsubscribe footer is appended if the template has none, instead of rejecting with NO_UNSUBSCRIBE_LINK.
    #[serde(rename = "complianceFooter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compliance_footer: Option<EspAddOmnichannelPathComplianceFooter>,
    /// How the template sync treats a copy already in the ESP: 'update' (default) edits it in place, 'create_new' adds another.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<EspAddOmnichannelPathMode>,
}

impl EspAddOmnichannelPath {
    pub fn builder() -> EspAddOmnichannelPathBuilder {
        <EspAddOmnichannelPathBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspAddOmnichannelPathBuilder {
    esp_provider: Option<String>,
    template_id: Option<String>,
    name: Option<String>,
    subject: Option<String>,
    preview_text: Option<String>,
    include_audience_ids: Option<Vec<String>>,
    exclude_audience_ids: Option<Vec<String>>,
    editor_type: Option<EspAddOmnichannelPathEditorType>,
    compliance_footer: Option<EspAddOmnichannelPathComplianceFooter>,
    mode: Option<EspAddOmnichannelPathMode>,
}

impl EspAddOmnichannelPathBuilder {
    pub fn esp_provider(mut self, value: impl Into<String>) -> Self {
        self.esp_provider = Some(value.into());
        self
    }

    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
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

    pub fn include_audience_ids(mut self, value: Vec<String>) -> Self {
        self.include_audience_ids = Some(value);
        self
    }

    pub fn exclude_audience_ids(mut self, value: Vec<String>) -> Self {
        self.exclude_audience_ids = Some(value);
        self
    }

    pub fn editor_type(mut self, value: EspAddOmnichannelPathEditorType) -> Self {
        self.editor_type = Some(value);
        self
    }

    pub fn compliance_footer(mut self, value: EspAddOmnichannelPathComplianceFooter) -> Self {
        self.compliance_footer = Some(value);
        self
    }

    pub fn mode(mut self, value: EspAddOmnichannelPathMode) -> Self {
        self.mode = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspAddOmnichannelPath`].
    /// This method will fail if any of the following fields are not set:
    /// - [`template_id`](EspAddOmnichannelPathBuilder::template_id)
    /// - [`include_audience_ids`](EspAddOmnichannelPathBuilder::include_audience_ids)
    pub fn build(self) -> Result<EspAddOmnichannelPath, BuildError> {
        Ok(EspAddOmnichannelPath {
            esp_provider: self.esp_provider,
            template_id: self
                .template_id
                .ok_or_else(|| BuildError::missing_field("template_id"))?,
            name: self.name,
            subject: self.subject,
            preview_text: self.preview_text,
            include_audience_ids: self
                .include_audience_ids
                .ok_or_else(|| BuildError::missing_field("include_audience_ids"))?,
            exclude_audience_ids: self.exclude_audience_ids,
            editor_type: self.editor_type,
            compliance_footer: self.compliance_footer,
            mode: self.mode,
        })
    }
}
