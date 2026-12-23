use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ListsClient {
    pub http_client: HttpClient,
}

impl ListsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Lists the brand sends to through nexmail, by name, with their subscribed member counts. Requires the brand to send through nexmail: 403 NATIVE_SENDING_DISABLED when the organization does not, 404 when the brand has no sending domain set up.
    ///
    /// **Required scope:** `lists:read`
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
    ///     client.lists.list(&"clientId".to_string(), None).await;
    /// }
    /// ```
    pub async fn list(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ListsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/lists",
                    crate::path::segment(client_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Creates a list by name, optionally with double opt-in. A new list is open to browser signup forms unless openToForms is false. Names are unique per brand, case-insensitive: a live list with the name comes back as it is, with created false and its settings unchanged (so a retry is safe). 409 when the name belongs to a list that was deleted. Requires the brand to send through nexmail: 403 NATIVE_SENDING_DISABLED when the organization does not, 404 when the brand has no sending domain set up.
    ///
    /// **Required scope:** `lists:write`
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
    ///         .lists
    ///         .create(
    ///             &"clientId".to_string(),
    ///             &CreateList {
    ///                 name: "name".to_string(),
    ///                 double_opt_in: None,
    ///                 open_to_forms: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        client_id: &str,
        request: &CreateList,
        options: Option<RequestOptions>,
    ) -> Result<CreateListResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/lists",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Creates or updates the profile like POST /profiles, then subscribes it with a consent record. Single opt-in lists subscribe the person at once. Double opt-in lists (the list's setting in nexmail) record the person as pending and send them a confirmation email; they are subscribed, and the list's flows start, only when they confirm. A repeat call within 24 hours sends no second email, and an unconfirmed signup expires after 7 days. There is no way to skip confirmation over the API: imports with existing consent go through the dashboard. A person who unsubscribed is subscribed again only through this call, which is a new consent and is recorded as one; it also lifts their unsubscribe from the brand. Suppressions for hard bounces, spam complaints and manual or imported suppressions are never lifted: the membership is recorded and suppressed comes back true (on a double opt-in list, no confirmation email is sent). already_subscribed means nothing changed and no consent record was written. Requires the brand to send through nexmail: 403 NATIVE_SENDING_DISABLED when the organization does not, 404 when the brand has no sending domain set up.
    ///
    /// **Required scope:** `lists:write`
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
    ///         .lists
    ///         .subscribe(
    ///             &"clientId".to_string(),
    ///             &"listId".to_string(),
    ///             &Subscribe {
    ///                 email: "email".to_string(),
    ///                 consent: Consent {
    ///                     source: "source".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 external_id: None,
    ///                 first_name: None,
    ///                 last_name: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn subscribe(
        &self,
        client_id: &str,
        list_id: &str,
        request: &Subscribe,
        options: Option<RequestOptions>,
    ) -> Result<SubscribeResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/lists/{}/subscribe",
                    crate::path::segment(client_id),
                    crate::path::segment(list_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The single subscribe, for up to 100 people in one call, each with a result of their own in request order. The list's opt-in setting applies to everyone (pending and a confirmation email on a double opt-in list; there is no skip). Idempotent per person: someone already subscribed comes back already_subscribed with nothing written, and a pending person is not emailed again within 24 hours, so a retried call is safe. An address given twice is handled once. A person whose profile cannot be written (properties past the per-profile bounds) comes back failed, and the others are still subscribed. Each person may carry their own consent proof; the call's consent applies to the rest. Requires the brand to send through nexmail: 403 NATIVE_SENDING_DISABLED when the organization does not, 404 when the brand has no sending domain set up.
    ///
    /// **Required scope:** `lists:write`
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
    ///         .lists
    ///         .subscribe_bulk(
    ///             &"clientId".to_string(),
    ///             &"listId".to_string(),
    ///             &BulkSubscribe {
    ///                 profiles: vec![BulkSubscribeProfile {
    ///                     email: "email".to_string(),
    ///                     ..Default::default()
    ///                 }],
    ///                 consent: Consent {
    ///                     source: "source".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn subscribe_bulk(
        &self,
        client_id: &str,
        list_id: &str,
        request: &BulkSubscribe,
        options: Option<RequestOptions>,
    ) -> Result<BulkSubscribeResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/lists/{}/subscribe/bulk",
                    crate::path::segment(client_id),
                    crate::path::segment(list_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Members of the list with their status (subscribed, pending or unsubscribed), oldest first, a page at a time: pass the response's nextCursor as cursor for the next page. Members who join during paging appear on a later page. Requires the brand to send through nexmail: 403 NATIVE_SENDING_DISABLED when the organization does not, 404 when the brand has no sending domain set up.
    ///
    /// **Required scope:** `lists:read`
    ///
    /// # Arguments
    ///
    /// * `status` - Only members in this status; default all
    /// * `cursor` - nextCursor from the previous page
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
    ///         .lists
    ///         .members(
    ///             &"clientId".to_string(),
    ///             &"listId".to_string(),
    ///             &MembersQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn members(
        &self,
        client_id: &str,
        list_id: &str,
        request: &MembersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListMembersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/lists/{}/members",
                    crate::path::segment(client_id),
                    crate::path::segment(list_id)
                ),
                None,
                QueryBuilder::new()
                    .serialize("status", request.status.clone())
                    .string("cursor", request.cursor.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Removes every profile of the brand with this email (case-insensitive) from the list, with a consent record per change. Other lists and the brand-wide email consent are unchanged. not_subscribed means nothing changed. Requires the brand to send through nexmail: 403 NATIVE_SENDING_DISABLED when the organization does not, 404 when the brand has no sending domain set up.
    ///
    /// **Required scope:** `lists:write`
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
    ///         .lists
    ///         .unsubscribe(
    ///             &"clientId".to_string(),
    ///             &"listId".to_string(),
    ///             &Unsubscribe {
    ///                 email: "email".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn unsubscribe(
        &self,
        client_id: &str,
        list_id: &str,
        request: &Unsubscribe,
        options: Option<RequestOptions>,
    ) -> Result<UnsubscribeResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/lists/{}/unsubscribe",
                    crate::path::segment(client_id),
                    crate::path::segment(list_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
