pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OmnichannelDraftPath {
    /// The path's email message id in the ESP
    #[serde(rename = "espMessageId")]
    #[serde(default)]
    pub esp_message_id: String,
    /// Message name in the ESP
    #[serde(default)]
    pub name: String,
    /// nexmail template the email was built from
    #[serde(rename = "nexmailTemplateId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nexmail_template_id: Option<String>,
    #[serde(rename = "includeAudienceIds")]
    #[serde(default)]
    pub include_audience_ids: Vec<String>,
    #[serde(rename = "excludeAudienceIds")]
    #[serde(default)]
    pub exclude_audience_ids: Vec<String>,
}

impl OmnichannelDraftPath {
    pub fn builder() -> OmnichannelDraftPathBuilder {
        <OmnichannelDraftPathBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OmnichannelDraftPathBuilder {
    esp_message_id: Option<String>,
    name: Option<String>,
    nexmail_template_id: Option<String>,
    include_audience_ids: Option<Vec<String>>,
    exclude_audience_ids: Option<Vec<String>>,
}

impl OmnichannelDraftPathBuilder {
    pub fn esp_message_id(mut self, value: impl Into<String>) -> Self {
        self.esp_message_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn nexmail_template_id(mut self, value: impl Into<String>) -> Self {
        self.nexmail_template_id = Some(value.into());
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

    /// Consumes the builder and constructs a [`OmnichannelDraftPath`].
    /// This method will fail if any of the following fields are not set:
    /// - [`esp_message_id`](OmnichannelDraftPathBuilder::esp_message_id)
    /// - [`name`](OmnichannelDraftPathBuilder::name)
    /// - [`include_audience_ids`](OmnichannelDraftPathBuilder::include_audience_ids)
    /// - [`exclude_audience_ids`](OmnichannelDraftPathBuilder::exclude_audience_ids)
    pub fn build(self) -> Result<OmnichannelDraftPath, BuildError> {
        Ok(OmnichannelDraftPath {
            esp_message_id: self
                .esp_message_id
                .ok_or_else(|| BuildError::missing_field("esp_message_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            nexmail_template_id: self.nexmail_template_id,
            include_audience_ids: self
                .include_audience_ids
                .ok_or_else(|| BuildError::missing_field("include_audience_ids"))?,
            exclude_audience_ids: self
                .exclude_audience_ids
                .ok_or_else(|| BuildError::missing_field("exclude_audience_ids"))?,
        })
    }
}
