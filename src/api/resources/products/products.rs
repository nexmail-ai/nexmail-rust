use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ProductsClient {
    pub http_client: HttpClient,
}

impl ProductsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Without q, returns the catalog newest-first. With q, runs semantic search over the catalog falling back to keyword matching, ranked by relevance.
    ///
    /// **Required scope:** `products:read`
    ///
    /// # Arguments
    ///
    /// * `q` - Search query. Omit to list the whole catalog.
    /// * `limit` - Max 250, default 50
    /// * `offset` - Ignored when q is present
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
    ///         .products
    ///         .list(
    ///             &"clientId".to_string(),
    ///             &ProductsListQueryRequest {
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
        request: &ProductsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProductList, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/products",
                    crate::path::segment(client_id)
                ),
                None,
                QueryBuilder::new()
                    .string("q", request.q.clone())
                    .int("limit", request.limit.clone())
                    .int("offset", request.offset.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Upserts on externalId. If this brand also has a connected storefront integration, that sync writes the same rows and may overwrite these values on its next run.
    ///
    /// **Required scope:** `products:write`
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
    ///         .products
    ///         .upsert(
    ///             &"clientId".to_string(),
    ///             &ProductInput {
    ///                 external_id: "sku-tee-blue".to_string(),
    ///                 title: "Organic Cotton Tee".to_string(),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn upsert(
        &self,
        client_id: &str,
        request: &ProductInput,
        options: Option<RequestOptions>,
    ) -> Result<ProductResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/products",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// **Required scope:** `products:read`
    ///
    /// # Arguments
    ///
    /// * `product_id` - nexmail product id, or your externalId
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
    ///         .products
    ///         .get(&"clientId".to_string(), &"productId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        client_id: &str,
        product_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ProductResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/products/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(product_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Soft-deletes by archiving. A storefront sync that still lists the product will restore it on its next run.
    ///
    /// **Required scope:** `products:write`
    ///
    /// # Arguments
    ///
    /// * `product_id` - nexmail product id, or your externalId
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
    ///         .products
    ///         .delete(&"clientId".to_string(), &"productId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        client_id: &str,
        product_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedProductResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!(
                    "api/v1/public/brands/{}/products/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(product_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Upserts many products in one call, matching on externalId. Items are independent: one bad item is reported in results and does not roll back the others.
    ///
    /// **Required scope:** `products:write`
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
    ///         .products
    ///         .bulk_upsert(
    ///             &"clientId".to_string(),
    ///             &BulkProductUpsert {
    ///                 products: vec![ProductInput {
    ///                     external_id: "sku-tee-blue".to_string(),
    ///                     title: "Organic Cotton Tee".to_string(),
    ///                     ..Default::default()
    ///                 }],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn bulk_upsert(
        &self,
        client_id: &str,
        request: &BulkProductUpsert,
        options: Option<RequestOptions>,
    ) -> Result<BulkProductUpsertResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/products/bulk",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
