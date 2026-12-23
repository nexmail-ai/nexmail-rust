use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct EventsClient {
    pub http_client: HttpClient,
}

impl EventsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Creates or updates the profile like POST /profiles (userId, email or externalId required), stores the event, and starts every live flow triggered by this metric for that profile if it consents to email marketing. Send a uniqueId to make retries safe: the same uniqueId is stored once and starts flows once. Refused with 422: a metric name nexmail writes itself (email engagement, bounces, subscribes, unsubscribes), or a new name once the brand already sends 200 distinct names. 'Placed Order' and the other commerce metrics are read as orders, product views, carts and checkouts by analytics. Requires the brand to send email or push through nexmail: 403 NATIVE_SENDING_DISABLED when it does neither, 404 when it sends email and has no sending domain set up.
    ///
    /// **Required scope:** `events:write`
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
    ///         .events
    ///         .create(
    ///             &"clientId".to_string(),
    ///             &Event {
    ///                 metric: "metric".to_string(),
    ///                 profile: EventProfile {
    ///                     ..Default::default()
    ///                 },
    ///                 properties: None,
    ///                 value: None,
    ///                 time: None,
    ///                 unique_id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        client_id: &str,
        request: &Event,
        options: Option<RequestOptions>,
    ) -> Result<EventResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/events",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
