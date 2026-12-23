pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EspCampaignResult {
    #[serde(default)]
    pub success: bool,
    #[serde(rename = "espCampaignId")]
    #[serde(default)]
    pub esp_campaign_id: String,
    #[serde(rename = "espProvider")]
    #[serde(default)]
    pub esp_provider: String,
    /// ESP-side status, e.g. 'draft', 'scheduled'
    #[serde(default)]
    pub status: String,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// Deep link to the campaign in the ESP
    #[serde(rename = "editUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit_url: Option<String>,
}

impl EspCampaignResult {
    pub fn builder() -> EspCampaignResultBuilder {
        <EspCampaignResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspCampaignResultBuilder {
    success: Option<bool>,
    esp_campaign_id: Option<String>,
    esp_provider: Option<String>,
    status: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
    edit_url: Option<String>,
}

impl EspCampaignResultBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    pub fn esp_campaign_id(mut self, value: impl Into<String>) -> Self {
        self.esp_campaign_id = Some(value.into());
        self
    }

    pub fn esp_provider(mut self, value: impl Into<String>) -> Self {
        self.esp_provider = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn edit_url(mut self, value: impl Into<String>) -> Self {
        self.edit_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EspCampaignResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](EspCampaignResultBuilder::success)
    /// - [`esp_campaign_id`](EspCampaignResultBuilder::esp_campaign_id)
    /// - [`esp_provider`](EspCampaignResultBuilder::esp_provider)
    /// - [`status`](EspCampaignResultBuilder::status)
    /// - [`created_at`](EspCampaignResultBuilder::created_at)
    pub fn build(self) -> Result<EspCampaignResult, BuildError> {
        Ok(EspCampaignResult {
            success: self
                .success
                .ok_or_else(|| BuildError::missing_field("success"))?,
            esp_campaign_id: self
                .esp_campaign_id
                .ok_or_else(|| BuildError::missing_field("esp_campaign_id"))?,
            esp_provider: self
                .esp_provider
                .ok_or_else(|| BuildError::missing_field("esp_provider"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            edit_url: self.edit_url,
        })
    }
}
