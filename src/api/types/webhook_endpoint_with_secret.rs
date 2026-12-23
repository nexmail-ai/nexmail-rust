pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookEndpointWithSecret {
    #[serde(default)]
    pub id: String,
    /// Destination URL. Must be https.
    #[serde(default)]
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Event types delivered to this endpoint
    #[serde(rename = "enabledEvents")]
    #[serde(default)]
    pub enabled_events: Vec<WebhookEndpointWithSecretEnabledEventsItem>,
    /// Restricts delivery to one brand. Null means every brand in the organization.
    #[serde(rename = "clientId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Automatically set to disabled after sustained delivery failures, or when the endpoint returns 410 Gone. PATCH it back to active to resume.
    #[serde(default)]
    pub status: WebhookEndpointWithSecretStatus,
    /// Consecutive failed deliveries; resets on any success.
    #[serde(rename = "consecutiveFailures")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub consecutive_failures: f64,
    #[serde(rename = "lastSuccessAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_success_at: Option<String>,
    #[serde(rename = "lastFailureAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_failure_at: Option<String>,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    pub created_at: String,
    /// Signing secret, shown once. Verify each delivery by computing HMAC-SHA256 over "<timestamp>.<rawBody>" using this value and comparing against the v1 field of the NexMail-Signature header.
    #[serde(default)]
    pub secret: String,
}

impl WebhookEndpointWithSecret {
    pub fn builder() -> WebhookEndpointWithSecretBuilder {
        <WebhookEndpointWithSecretBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookEndpointWithSecretBuilder {
    id: Option<String>,
    url: Option<String>,
    description: Option<String>,
    enabled_events: Option<Vec<WebhookEndpointWithSecretEnabledEventsItem>>,
    client_id: Option<String>,
    status: Option<WebhookEndpointWithSecretStatus>,
    consecutive_failures: Option<f64>,
    last_success_at: Option<String>,
    last_failure_at: Option<String>,
    created_at: Option<String>,
    secret: Option<String>,
}

impl WebhookEndpointWithSecretBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn enabled_events(
        mut self,
        value: Vec<WebhookEndpointWithSecretEnabledEventsItem>,
    ) -> Self {
        self.enabled_events = Some(value);
        self
    }

    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: WebhookEndpointWithSecretStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn consecutive_failures(mut self, value: f64) -> Self {
        self.consecutive_failures = Some(value);
        self
    }

    pub fn last_success_at(mut self, value: impl Into<String>) -> Self {
        self.last_success_at = Some(value.into());
        self
    }

    pub fn last_failure_at(mut self, value: impl Into<String>) -> Self {
        self.last_failure_at = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn secret(mut self, value: impl Into<String>) -> Self {
        self.secret = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebhookEndpointWithSecret`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WebhookEndpointWithSecretBuilder::id)
    /// - [`url`](WebhookEndpointWithSecretBuilder::url)
    /// - [`enabled_events`](WebhookEndpointWithSecretBuilder::enabled_events)
    /// - [`status`](WebhookEndpointWithSecretBuilder::status)
    /// - [`consecutive_failures`](WebhookEndpointWithSecretBuilder::consecutive_failures)
    /// - [`created_at`](WebhookEndpointWithSecretBuilder::created_at)
    /// - [`secret`](WebhookEndpointWithSecretBuilder::secret)
    pub fn build(self) -> Result<WebhookEndpointWithSecret, BuildError> {
        Ok(WebhookEndpointWithSecret {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            description: self.description,
            enabled_events: self
                .enabled_events
                .ok_or_else(|| BuildError::missing_field("enabled_events"))?,
            client_id: self.client_id,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            consecutive_failures: self
                .consecutive_failures
                .ok_or_else(|| BuildError::missing_field("consecutive_failures"))?,
            last_success_at: self.last_success_at,
            last_failure_at: self.last_failure_at,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            secret: self
                .secret
                .ok_or_else(|| BuildError::missing_field("secret"))?,
        })
    }
}
