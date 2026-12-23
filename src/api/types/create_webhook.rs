pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateWebhook {
    /// Destination URL. Must be https.
    #[serde(default)]
    pub url: String,
    /// Event types to deliver. At least one.
    #[serde(rename = "enabledEvents")]
    #[serde(default)]
    pub enabled_events: Vec<CreateWebhookEnabledEventsItem>,
    /// Restrict delivery to a single brand. Omit to receive events for every brand.
    #[serde(rename = "clientId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Free-text label to help you tell endpoints apart
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl CreateWebhook {
    pub fn builder() -> CreateWebhookBuilder {
        <CreateWebhookBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWebhookBuilder {
    url: Option<String>,
    enabled_events: Option<Vec<CreateWebhookEnabledEventsItem>>,
    client_id: Option<String>,
    description: Option<String>,
}

impl CreateWebhookBuilder {
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn enabled_events(mut self, value: Vec<CreateWebhookEnabledEventsItem>) -> Self {
        self.enabled_events = Some(value);
        self
    }

    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateWebhook`].
    /// This method will fail if any of the following fields are not set:
    /// - [`url`](CreateWebhookBuilder::url)
    /// - [`enabled_events`](CreateWebhookBuilder::enabled_events)
    pub fn build(self) -> Result<CreateWebhook, BuildError> {
        Ok(CreateWebhook {
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            enabled_events: self
                .enabled_events
                .ok_or_else(|| BuildError::missing_field("enabled_events"))?,
            client_id: self.client_id,
            description: self.description,
        })
    }
}
