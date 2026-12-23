pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OmnichannelDraft {
    /// The omnichannel campaign id in the ESP
    #[serde(rename = "espCampaignId")]
    #[serde(default)]
    pub esp_campaign_id: String,
    /// Display name (the campaign's first email subject)
    #[serde(default)]
    pub name: String,
    /// ISO 8601
    #[serde(rename = "createdAt")]
    #[serde(default)]
    pub created_at: String,
    #[serde(rename = "editUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit_url: Option<String>,
    #[serde(default)]
    pub paths: Vec<OmnichannelDraftPath>,
}

impl OmnichannelDraft {
    pub fn builder() -> OmnichannelDraftBuilder {
        <OmnichannelDraftBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OmnichannelDraftBuilder {
    esp_campaign_id: Option<String>,
    name: Option<String>,
    created_at: Option<String>,
    edit_url: Option<String>,
    paths: Option<Vec<OmnichannelDraftPath>>,
}

impl OmnichannelDraftBuilder {
    pub fn esp_campaign_id(mut self, value: impl Into<String>) -> Self {
        self.esp_campaign_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn edit_url(mut self, value: impl Into<String>) -> Self {
        self.edit_url = Some(value.into());
        self
    }

    pub fn paths(mut self, value: Vec<OmnichannelDraftPath>) -> Self {
        self.paths = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OmnichannelDraft`].
    /// This method will fail if any of the following fields are not set:
    /// - [`esp_campaign_id`](OmnichannelDraftBuilder::esp_campaign_id)
    /// - [`name`](OmnichannelDraftBuilder::name)
    /// - [`created_at`](OmnichannelDraftBuilder::created_at)
    /// - [`paths`](OmnichannelDraftBuilder::paths)
    pub fn build(self) -> Result<OmnichannelDraft, BuildError> {
        Ok(OmnichannelDraft {
            esp_campaign_id: self
                .esp_campaign_id
                .ok_or_else(|| BuildError::missing_field("esp_campaign_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            edit_url: self.edit_url,
            paths: self
                .paths
                .ok_or_else(|| BuildError::missing_field("paths"))?,
        })
    }
}
