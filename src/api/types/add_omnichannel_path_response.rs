pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AddOmnichannelPathResponse {
    #[serde(default)]
    pub success: bool,
    /// The omnichannel campaign id
    #[serde(rename = "espCampaignId")]
    #[serde(default)]
    pub esp_campaign_id: String,
    /// The new email's message id
    #[serde(rename = "espMessageId")]
    #[serde(default)]
    pub esp_message_id: String,
    #[serde(rename = "editUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit_url: Option<String>,
}

impl AddOmnichannelPathResponse {
    pub fn builder() -> AddOmnichannelPathResponseBuilder {
        <AddOmnichannelPathResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddOmnichannelPathResponseBuilder {
    success: Option<bool>,
    esp_campaign_id: Option<String>,
    esp_message_id: Option<String>,
    edit_url: Option<String>,
}

impl AddOmnichannelPathResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    pub fn esp_campaign_id(mut self, value: impl Into<String>) -> Self {
        self.esp_campaign_id = Some(value.into());
        self
    }

    pub fn esp_message_id(mut self, value: impl Into<String>) -> Self {
        self.esp_message_id = Some(value.into());
        self
    }

    pub fn edit_url(mut self, value: impl Into<String>) -> Self {
        self.edit_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AddOmnichannelPathResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](AddOmnichannelPathResponseBuilder::success)
    /// - [`esp_campaign_id`](AddOmnichannelPathResponseBuilder::esp_campaign_id)
    /// - [`esp_message_id`](AddOmnichannelPathResponseBuilder::esp_message_id)
    pub fn build(self) -> Result<AddOmnichannelPathResponse, BuildError> {
        Ok(AddOmnichannelPathResponse {
            success: self
                .success
                .ok_or_else(|| BuildError::missing_field("success"))?,
            esp_campaign_id: self
                .esp_campaign_id
                .ok_or_else(|| BuildError::missing_field("esp_campaign_id"))?,
            esp_message_id: self
                .esp_message_id
                .ok_or_else(|| BuildError::missing_field("esp_message_id"))?,
            edit_url: self.edit_url,
        })
    }
}
