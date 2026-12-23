use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TemplatesClient {
    pub http_client: HttpClient,
}

impl TemplatesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// **Required scope:** `templates:read`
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
    ///         .templates
    ///         .list(
    ///             &"clientId".to_string(),
    ///             &TemplatesListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        client_id: &str,
        request: &TemplatesListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TemplateList, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/templates",
                    crate::path::segment(client_id)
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

    /// Opens a production ticket from your brief and returns its id immediately. An alias of POST /v1/public/brands/{clientId}/tickets, which is the same call under the name that describes it: production starts straight away, a NexMail lead reviews the result and publishes it to you, and the ticket.* webhooks announce each move. templateId in the response is always null here, because a commission has no document until one is built and published to you; the ticket reports it as soon as there is one. generationId is kept as a correlation id and now carries the ticket id, so an integration matching webhooks on it still works. Commissioned work is covered by the brand Base or White Glove plan rather than by the monthly email allowance, and a brand may have ten open tickets (queued, in production or in review) at once.
    ///
    /// **Required scope:** `templates:write`
    /// **Rate limit:** This endpoint is expensive to serve and is metered more tightly than ordinary reads and writes. The budget is shared across every key in your organization. Read the `X-RateLimit-*` response headers for your current allowance.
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
    ///         .templates
    ///         .generate(
    ///             &"clientId".to_string(),
    ///             &GenerateTemplate {
    ///                 prompt: "prompt".to_string(),
    ///                 name: None,
    ///                 subject: None,
    ///                 preview_text: None,
    ///                 creative_mode: None,
    ///                 attached_product_ids: None,
    ///                 on_unresolved: None,
    ///                 external_id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn generate(
        &self,
        client_id: &str,
        request: &GenerateTemplate,
        options: Option<RequestOptions>,
    ) -> Result<GenerationStartedResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/templates",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Includes the compiled HTML when the template has been compiled.
    ///
    /// **Required scope:** `templates:read`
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
    ///         .templates
    ///         .get(&"clientId".to_string(), &"templateId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        client_id: &str,
        template_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<TemplateResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/templates/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(template_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Removes the design from My Emails and from this API. It is archived rather than erased, the same as deleting it in the app. A design whose ticket is still open or scheduled answers 409: cancel the ticket instead, which archives the design with it when it was never exported. A scheduled ticket can be cancelled once its campaign is stopped in your sending platform, which returns the ticket to review on its own; a design kept by that cancel can then be archived here.
    ///
    /// **Required scope:** `templates:write`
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
    ///         .templates
    ///         .delete(&"clientId".to_string(), &"templateId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        client_id: &str,
        template_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedTemplateResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!(
                    "api/v1/public/brands/{}/templates/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(template_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Validates a template before sending: links, images, unsubscribe, merge tags, accessibility and more.
    ///
    /// **Required scope:** `templates:read`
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
    ///         .templates
    ///         .run_preflight(&"clientId".to_string(), &"templateId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn run_preflight(
        &self,
        client_id: &str,
        template_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<PreflightResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/templates/{}/preflight",
                    crate::path::segment(client_id),
                    crate::path::segment(template_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Opens a revision round on the commission this template was produced for: the design goes back into production and comes back to you changed. An alias of POST /v1/public/brands/{clientId}/tickets/{ticketId}/revisions, resolved by looking up the ticket behind the template, so it carries that endpoint's rules -- only valid while the ticket is waiting on your review. Rounds are unlimited. A template that was not commissioned through the service has no round to open and answers 400. The prompt is the whole instruction: the other request fields are accepted and ignored, and each says so.
    ///
    /// **Required scope:** `templates:write`
    /// **Rate limit:** This endpoint is expensive to serve and is metered more tightly than ordinary reads and writes. The budget is shared across every key in your organization. Read the `X-RateLimit-*` response headers for your current allowance.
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
    ///         .templates
    ///         .edit(
    ///             &"clientId".to_string(),
    ///             &"templateId".to_string(),
    ///             &EditTemplate {
    ///                 prompt: "prompt".to_string(),
    ///                 name: None,
    ///                 subject: None,
    ///                 preview_text: None,
    ///                 attached_product_ids: None,
    ///                 on_unresolved: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn edit(
        &self,
        client_id: &str,
        template_id: &str,
        request: &EditTemplate,
        options: Option<RequestOptions>,
    ) -> Result<GenerationStartedResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/templates/{}/edit",
                    crate::path::segment(client_id),
                    crate::path::segment(template_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
