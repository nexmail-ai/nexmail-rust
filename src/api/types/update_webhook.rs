pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateWebhook {
    /// Destination URL. Must be https.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(rename = "enabledEvents")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_events: Option<Vec<UpdateWebhookEnabledEventsItem>>,
    /// Free-text label
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Set to active to resume delivery on an auto-disabled endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<UpdateWebhookStatus>,
}

impl UpdateWebhook {
    pub fn builder() -> UpdateWebhookBuilder {
        <UpdateWebhookBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateWebhookBuilder {
    url: Option<String>,
    enabled_events: Option<Vec<UpdateWebhookEnabledEventsItem>>,
    description: Option<String>,
    status: Option<UpdateWebhookStatus>,
}

impl UpdateWebhookBuilder {
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn enabled_events(mut self, value: Vec<UpdateWebhookEnabledEventsItem>) -> Self {
        self.enabled_events = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn status(mut self, value: UpdateWebhookStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateWebhook`].
    pub fn build(self) -> Result<UpdateWebhook, BuildError> {
        Ok(UpdateWebhook {
            url: self.url,
            enabled_events: self.enabled_events,
            description: self.description,
            status: self.status,
        })
    }
}
