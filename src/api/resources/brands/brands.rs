use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct BrandsClient {
    pub http_client: HttpClient,
}

impl BrandsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// **Required scope:** `brands:read`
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
    ///         .brands
    ///         .list(
    ///             &BrandsListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &BrandsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BrandList, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v1/public/brands",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .int("offset", request.offset.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Creates a brand and its profile on the plan named in `plan` (required). When scrapeWebsite is true, AI extraction runs asynchronously against websiteUrl; poll GET /brands/{clientId}/extraction for progress. Subject to your plan's brand limit.
    ///
    /// **Required scope:** `brands:write`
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
    ///         .brands
    ///         .create(
    ///             &CreateBrand {
    ///                 name: "Acme Supply Co.".to_string(),
    ///                 plan: BrandPlan::WhiteGloveTrial,
    ///                 trial_brief: None,
    ///                 website_url: None,
    ///                 scrape_website: None,
    ///                 profile: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateBrand,
        options: Option<RequestOptions>,
    ) -> Result<CreateBrandResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                "api/v1/public/brands",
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
    ///     client.brands.get(&"clientId".to_string(), None).await;
    /// }
    /// ```
    pub async fn get(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<BrandResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v1/public/brands/{}", crate::path::segment(client_id)),
                None,
                None,
                options,
            )
            .await
    }

    /// Only the fields you send are changed. writingStyleGuidelines, socialLinks and socialIcons are merged rather than replaced, so a partial update keeps the sub-fields and platforms you did not name.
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
    ///         .brands
    ///         .update(
    ///             &"clientId".to_string(),
    ///             &BrandProfileInput {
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
        request: &BrandProfileInput,
        options: Option<RequestOptions>,
    ) -> Result<BrandResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("api/v1/public/brands/{}", crate::path::segment(client_id)),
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
    ///         .brands
    ///         .extraction_status(&"clientId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn extraction_status(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<BrandExtraction, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/extraction",
                    crate::path::segment(client_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Queues an AI extraction pass against the brand website and returns immediately. Re-running overwrites extracted fields; values you set explicitly may be replaced.
    ///
    /// **Required scope:** `brands:write`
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
    ///         .brands
    ///         .trigger_extraction(
    ///             &"clientId".to_string(),
    ///             &TriggerExtraction {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn trigger_extraction(
        &self,
        client_id: &str,
        request: &TriggerExtraction,
        options: Option<RequestOptions>,
    ) -> Result<BrandExtraction, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/extraction",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
