pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EspExportRecord {
    #[serde(rename = "templateId")]
    #[serde(default)]
    pub template_id: String,
    #[serde(rename = "espProvider")]
    #[serde(default)]
    pub esp_provider: String,
    #[serde(rename = "espTemplateId")]
    #[serde(default)]
    pub esp_template_id: String,
    /// 'code' or 'hybrid'
    #[serde(rename = "editorType")]
    #[serde(default)]
    pub editor_type: String,
    /// Edit URL in the ESP
    #[serde(rename = "editUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit_url: Option<String>,
    /// ISO 8601
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    pub updated_at: String,
}

impl EspExportRecord {
    pub fn builder() -> EspExportRecordBuilder {
        <EspExportRecordBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspExportRecordBuilder {
    template_id: Option<String>,
    esp_provider: Option<String>,
    esp_template_id: Option<String>,
    editor_type: Option<String>,
    edit_url: Option<String>,
    updated_at: Option<String>,
}

impl EspExportRecordBuilder {
    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
        self
    }

    pub fn esp_provider(mut self, value: impl Into<String>) -> Self {
        self.esp_provider = Some(value.into());
        self
    }

    pub fn esp_template_id(mut self, value: impl Into<String>) -> Self {
        self.esp_template_id = Some(value.into());
        self
    }

    pub fn editor_type(mut self, value: impl Into<String>) -> Self {
        self.editor_type = Some(value.into());
        self
    }

    pub fn edit_url(mut self, value: impl Into<String>) -> Self {
        self.edit_url = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EspExportRecord`].
    /// This method will fail if any of the following fields are not set:
    /// - [`template_id`](EspExportRecordBuilder::template_id)
    /// - [`esp_provider`](EspExportRecordBuilder::esp_provider)
    /// - [`esp_template_id`](EspExportRecordBuilder::esp_template_id)
    /// - [`editor_type`](EspExportRecordBuilder::editor_type)
    /// - [`updated_at`](EspExportRecordBuilder::updated_at)
    pub fn build(self) -> Result<EspExportRecord, BuildError> {
        Ok(EspExportRecord {
            template_id: self
                .template_id
                .ok_or_else(|| BuildError::missing_field("template_id"))?,
            esp_provider: self
                .esp_provider
                .ok_or_else(|| BuildError::missing_field("esp_provider"))?,
            esp_template_id: self
                .esp_template_id
                .ok_or_else(|| BuildError::missing_field("esp_template_id"))?,
            editor_type: self
                .editor_type
                .ok_or_else(|| BuildError::missing_field("editor_type"))?,
            edit_url: self.edit_url,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
