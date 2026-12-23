use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct MessagesClient {
    pub http_client: HttpClient,
}

impl MessagesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Sends a push, an email, or both, to one person or to a list: a receipt, a login code, a new comment. Name people by email, by your own userId, or by both. It is accepted at once and sent within seconds; each person on each channel is a message of its own, to follow with GET /messages/{messageId}, GET /sends/{sendId} or the message.* webhooks. Someone who cannot be reached fails alone: their message comes back failed, with the reason, and the others go out. An address that bounced or complained is not sent to. A marketing unsubscribe does not stop these messages, so do not send marketing here. Send an Idempotency-Key to make retries safe.
    ///
    /// **Required scope:** `messages:send`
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
    ///         .messages
    ///         .send(
    ///             &"clientId".to_string(),
    ///             &SendMessage {
    ///                 to: SendMessageTo::MessageTo(MessageTo {
    ///                     ..Default::default()
    ///                 }),
    ///                 push: None,
    ///                 email: None,
    ///                 deliver: None,
    ///                 tags: None,
    ///                 sensitive: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn send(
        &self,
        client_id: &str,
        request: &SendMessage,
        options: Option<RequestOptions>,
    ) -> Result<AcceptedSendResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/messages",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// For content that differs per person: up to 100 sends, each as in POST /messages, and up to 1,000 people in all. The answer has one result per send, in your order. A malformed one refuses the whole request, and nothing is sent.
    ///
    /// **Required scope:** `messages:send`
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
    ///         .messages
    ///         .send_batch(
    ///             &"clientId".to_string(),
    ///             &SendMessageBatch {
    ///                 sends: vec![SendMessage {
    ///                     to: SendMessageTo::MessageTo(MessageTo {
    ///                         ..Default::default()
    ///                     }),
    ///                     push: None,
    ///                     email: None,
    ///                     deliver: None,
    ///                     tags: None,
    ///                     sensitive: None,
    ///                 }],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn send_batch(
        &self,
        client_id: &str,
        request: &SendMessageBatch,
        options: Option<RequestOptions>,
    ) -> Result<AcceptedSendsResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/messages/batch",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Takes the body of POST /messages and answers how many people each channel would reach, and why it would not reach the rest. Nothing is sent or stored.
    ///
    /// **Required scope:** `messages:send`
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
    ///         .messages
    ///         .estimate(
    ///             &"clientId".to_string(),
    ///             &SendMessage {
    ///                 to: SendMessageTo::MessageTo(MessageTo {
    ///                     ..Default::default()
    ///                 }),
    ///                 push: None,
    ///                 email: None,
    ///                 deliver: None,
    ///                 tags: None,
    ///                 sensitive: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn estimate(
        &self,
        client_id: &str,
        request: &SendMessage,
        options: Option<RequestOptions>,
    ) -> Result<SendEstimateResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/messages/estimate",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// How far one message to one person got. Messages are kept for 30 days.
    ///
    /// **Required scope:** `messages:send`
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
    ///         .messages
    ///         .get(&"clientId".to_string(), &"messageId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        client_id: &str,
        message_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<MessageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/messages/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(message_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// How many of one request's messages were sent, opened, failed and so on, per channel, and why they failed. Kept for 30 days.
    ///
    /// **Required scope:** `messages:send`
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
    ///         .messages
    ///         .get_send(&"clientId".to_string(), &"sendId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_send(
        &self,
        client_id: &str,
        send_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SendTotalsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/sends/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(send_id)
                ),
                None,
                None,
                options,
            )
            .await
    }
}
