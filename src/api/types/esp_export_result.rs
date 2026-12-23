pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EspExportResult {
    #[serde(default)]
    pub success: bool,
    #[serde(rename = "espTemplateId")]
    #[serde(default)]
    pub esp_template_id: String,
    #[serde(rename = "espProvider")]
    #[serde(default)]
    pub esp_provider: String,
    #[serde(rename = "exportedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub exported_at: DateTime<FixedOffset>,
    #[serde(rename = "editUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit_url: Option<String>,
    /// True when an existing ESP template was patched
    #[serde(rename = "wasUpdate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was_update: Option<bool>,
    /// Editor type actually used
    #[serde(rename = "editorType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor_type: Option<String>,
}

impl EspExportResult {
    pub fn builder() -> EspExportResultBuilder {
        <EspExportResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspExportResultBuilder {
    success: Option<bool>,
    esp_template_id: Option<String>,
    esp_provider: Option<String>,
    exported_at: Option<DateTime<FixedOffset>>,
    edit_url: Option<String>,
    was_update: Option<bool>,
    editor_type: Option<String>,
}

impl EspExportResultBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    pub fn esp_template_id(mut self, value: impl Into<String>) -> Self {
        self.esp_template_id = Some(value.into());
        self
    }

    pub fn esp_provider(mut self, value: impl Into<String>) -> Self {
        self.esp_provider = Some(value.into());
        self
    }

    pub fn exported_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.exported_at = Some(value);
        self
    }

    pub fn edit_url(mut self, value: impl Into<String>) -> Self {
        self.edit_url = Some(value.into());
        self
    }

    pub fn was_update(mut self, value: bool) -> Self {
        self.was_update = Some(value);
        self
    }

    pub fn editor_type(mut self, value: impl Into<String>) -> Self {
        self.editor_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EspExportResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](EspExportResultBuilder::success)
    /// - [`esp_template_id`](EspExportResultBuilder::esp_template_id)
    /// - [`esp_provider`](EspExportResultBuilder::esp_provider)
    /// - [`exported_at`](EspExportResultBuilder::exported_at)
    pub fn build(self) -> Result<EspExportResult, BuildError> {
        Ok(EspExportResult {
            success: self
                .success
                .ok_or_else(|| BuildError::missing_field("success"))?,
            esp_template_id: self
                .esp_template_id
                .ok_or_else(|| BuildError::missing_field("esp_template_id"))?,
            esp_provider: self
                .esp_provider
                .ok_or_else(|| BuildError::missing_field("esp_provider"))?,
            exported_at: self
                .exported_at
                .ok_or_else(|| BuildError::missing_field("exported_at"))?,
            edit_url: self.edit_url,
            was_update: self.was_update,
            editor_type: self.editor_type,
        })
    }
}
