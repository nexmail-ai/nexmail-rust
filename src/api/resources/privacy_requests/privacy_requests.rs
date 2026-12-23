use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct PrivacyRequestsClient {
    pub http_client: HttpClient,
}

impl PrivacyRequestsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// processing until the person's events are deleted (about 15 to 20 minutes after the request), then completed. 404 for a request of another brand.
    ///
    /// **Required scope:** `profiles:delete`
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
    ///         .privacy_requests
    ///         .get(&"clientId".to_string(), &"requestId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        client_id: &str,
        request_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<PrivacyRequestResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/privacy-requests/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(request_id)
                ),
                None,
                None,
                options,
            )
            .await
    }
}
