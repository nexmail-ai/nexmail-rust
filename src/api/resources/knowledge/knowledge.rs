use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct KnowledgeClient {
    pub http_client: HttpClient,
}

impl KnowledgeClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// **Required scope:** `brands:read`
    ///
    /// # Arguments
    ///
    /// * `search` - Matches the statement text
    /// * `limit` - Max 200, default 50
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
    ///         .knowledge
    ///         .list(
    ///             &"clientId".to_string(),
    ///             &KnowledgeListQueryRequest {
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
        request: &KnowledgeListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<KnowledgeEntryList, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/knowledge",
                    crate::path::segment(client_id)
                ),
                None,
                QueryBuilder::new()
                    .serialize("status", request.status.clone())
                    .serialize("type", request.r#type.clone())
                    .string("search", request.search.clone())
                    .int("limit", request.limit.clone())
                    .int("offset", request.offset.clone())
                    .build(),
                options,
            )
            .await
    }

    /// The entry is active immediately and used on the next design, like one added in the app.
    ///
    /// **Required scope:** `brands:write`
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
    ///         .knowledge
    ///         .create(
    ///             &"clientId".to_string(),
    ///             &KnowledgeEntryCreate {
    ///                 r#type: KnowledgeEntryCreateType::Fact,
    ///                 statement: "statement".to_string(),
    ///                 tags: None,
    ///                 channels: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        client_id: &str,
        request: &KnowledgeEntryCreate,
        options: Option<RequestOptions>,
    ) -> Result<KnowledgeEntryResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/knowledge",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// **Required scope:** `brands:read`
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
    ///         .knowledge
    ///         .get(&"clientId".to_string(), &"entryId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        client_id: &str,
        entry_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<KnowledgeEntryResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/knowledge/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(entry_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// **Required scope:** `brands:write`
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
    ///         .knowledge
    ///         .delete(&"clientId".to_string(), &"entryId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        client_id: &str,
        entry_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedKnowledgeEntryResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!(
                    "api/v1/public/brands/{}/knowledge/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(entry_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Only the fields you send are changed. tags and channels replace the existing lists.
    ///
    /// **Required scope:** `brands:write`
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
    ///         .knowledge
    ///         .update(
    ///             &"clientId".to_string(),
    ///             &"entryId".to_string(),
    ///             &KnowledgeEntryUpdate {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        client_id: &str,
        entry_id: &str,
        request: &KnowledgeEntryUpdate,
        options: Option<RequestOptions>,
    ) -> Result<KnowledgeEntryResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!(
                    "api/v1/public/brands/{}/knowledge/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(entry_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
