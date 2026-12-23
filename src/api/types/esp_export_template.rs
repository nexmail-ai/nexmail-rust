pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EspExportTemplate {
    /// nexmail template id to export
    #[serde(rename = "templateId")]
    #[serde(default)]
    pub template_id: String,
    /// Target provider. Omit to use the first connected ESP.
    #[serde(rename = "espProvider")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub esp_provider: Option<String>,
    /// 'update' patches the previously-exported ESP template in place; 'create_new' creates a fresh one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<EspExportTemplateMode>,
    /// 'code' ships static HTML; 'hybrid' makes live sections drag-and-drop editable where the ESP supports it. Defaults to 'hybrid', which Klaviyo receives as its native drag-and-drop blocks. Downgraded to 'code' only when the template has no editable region.
    #[serde(rename = "editorType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor_type: Option<EspExportTemplateEditorType>,
    /// Re-export even if already exported
    #[serde(rename = "forceExport")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_export: Option<bool>,
    /// When 'auto', a minimal unsubscribe footer is appended if the template has no working unsubscribe link, instead of rejecting the export.
    #[serde(rename = "complianceFooter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compliance_footer: Option<EspExportTemplateComplianceFooter>,
}

impl EspExportTemplate {
    pub fn builder() -> EspExportTemplateBuilder {
        <EspExportTemplateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspExportTemplateBuilder {
    template_id: Option<String>,
    esp_provider: Option<String>,
    mode: Option<EspExportTemplateMode>,
    editor_type: Option<EspExportTemplateEditorType>,
    force_export: Option<bool>,
    compliance_footer: Option<EspExportTemplateComplianceFooter>,
}

impl EspExportTemplateBuilder {
    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
        self
    }

    pub fn esp_provider(mut self, value: impl Into<String>) -> Self {
        self.esp_provider = Some(value.into());
        self
    }

    pub fn mode(mut self, value: EspExportTemplateMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn editor_type(mut self, value: EspExportTemplateEditorType) -> Self {
        self.editor_type = Some(value);
        self
    }

    pub fn force_export(mut self, value: bool) -> Self {
        self.force_export = Some(value);
        self
    }

    pub fn compliance_footer(mut self, value: EspExportTemplateComplianceFooter) -> Self {
        self.compliance_footer = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspExportTemplate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`template_id`](EspExportTemplateBuilder::template_id)
    pub fn build(self) -> Result<EspExportTemplate, BuildError> {
        Ok(EspExportTemplate {
            template_id: self
                .template_id
                .ok_or_else(|| BuildError::missing_field("template_id"))?,
            esp_provider: self.esp_provider,
            mode: self.mode,
            editor_type: self.editor_type,
            force_export: self.force_export,
            compliance_footer: self.compliance_footer,
        })
    }
}
