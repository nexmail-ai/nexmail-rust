use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct WebhooksClient {
    pub http_client: HttpClient,
}

impl WebhooksClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Signing secrets are never included; rotate one to obtain its value again.
    ///
    /// **Required scope:** `webhooks:read`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use nexmail::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Nexmail::new(config).expect("Failed to build client");
    ///     client.webhooks.list(None).await;
    /// }
    /// ```
    pub async fn list(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<WebhookEndpointList, ApiError> {
        self.http_client
            .execute_request(Method::GET, "api/v1/public/webhooks", None, None, options)
            .await
    }

    /// Returns the signing secret once. Store it: it is not retrievable afterwards, only replaceable via secret rotation.
    ///
    /// **Required scope:** `webhooks:write`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use nexmail::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Nexmail::new(config).expect("Failed to build client");
    ///     client
    ///         .webhooks
    ///         .create(
    ///             &CreateWebhook {
    ///                 url: "https://example.com/hooks/nexmail".to_string(),
    ///                 enabled_events: vec![
    ///                     CreateWebhookEnabledEventsItem::EmailGenerated,
    ///                     CreateWebhookEnabledEventsItem::BrandExtractionCompleted,
    ///                 ],
    ///                 client_id: None,
    ///                 description: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateWebhook,
        options: Option<RequestOptions>,
    ) -> Result<WebhookEndpointWithSecretResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                "api/v1/public/webhooks",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// **Required scope:** `webhooks:read`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use nexmail::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Nexmail::new(config).expect("Failed to build client");
    ///     client.webhooks.get(&"webhookId".to_string(), None).await;
    /// }
    /// ```
    pub async fn get(
        &self,
        webhook_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<WebhookEndpointResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/webhooks/{}",
                    crate::path::segment(webhook_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Deletes its delivery history too. Deliveries still in retry are abandoned.
    ///
    /// **Required scope:** `webhooks:write`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use nexmail::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Nexmail::new(config).expect("Failed to build client");
    ///     client.webhooks.delete(&"webhookId".to_string(), None).await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        webhook_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedWebhookResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!(
                    "api/v1/public/webhooks/{}",
                    crate::path::segment(webhook_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Only the fields you send are changed. Setting status back to active also clears the failure counter, so a re-enabled endpoint gets a full retry budget.
    ///
    /// **Required scope:** `webhooks:write`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use nexmail::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Nexmail::new(config).expect("Failed to build client");
    ///     client
    ///         .webhooks
    ///         .update(
    ///             &"webhookId".to_string(),
    ///             &UpdateWebhook {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        webhook_id: &str,
        request: &UpdateWebhook,
        options: Option<RequestOptions>,
    ) -> Result<WebhookEndpointResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!(
                    "api/v1/public/webhooks/{}",
                    crate::path::segment(webhook_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Issues a new secret and returns it once. The previous secret stops verifying immediately, so deploy the new one before rotating if you cannot tolerate rejected deliveries.
    ///
    /// **Required scope:** `webhooks:write`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use nexmail::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Nexmail::new(config).expect("Failed to build client");
    ///     client
    ///         .webhooks
    ///         .rotate_secret(&"webhookId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn rotate_secret(
        &self,
        webhook_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<WebhookEndpointWithSecretResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/webhooks/{}/secret",
                    crate::path::segment(webhook_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Newest first. Use this to diagnose why an endpoint stopped receiving events: it records the response status, the error and the retry schedule for each attempt.
    ///
    /// **Required scope:** `webhooks:read`
    ///
    /// # Arguments
    ///
    /// * `limit` - Max 100, default 50
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use nexmail::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Nexmail::new(config).expect("Failed to build client");
    ///     client
    ///         .webhooks
    ///         .list_deliveries(
    ///             &"webhookId".to_string(),
    ///             &ListDeliveriesQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_deliveries(
        &self,
        webhook_id: &str,
        request: &ListDeliveriesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WebhookDeliveryList, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/webhooks/{}/deliveries",
                    crate::path::segment(webhook_id)
                ),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .int("offset", request.offset.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Queues one delivery to this endpoint immediately, regardless of what it is subscribed to, so you can verify signature checking before wiring up real events. Payload data is synthetic.
    ///
    /// **Required scope:** `webhooks:write`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use nexmail::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Nexmail::new(config).expect("Failed to build client");
    ///     client
    ///         .webhooks
    ///         .send_test_delivery(
    ///             &"webhookId".to_string(),
    ///             &SendTestDelivery {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn send_test_delivery(
        &self,
        webhook_id: &str,
        request: &SendTestDelivery,
        options: Option<RequestOptions>,
    ) -> Result<SendTestDeliveryResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/webhooks/{}/deliveries",
                    crate::path::segment(webhook_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
