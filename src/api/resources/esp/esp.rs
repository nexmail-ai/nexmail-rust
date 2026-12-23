use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct EspClient {
    pub http_client: HttpClient,
}

impl EspClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// **Required scope:** `esp:read`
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
    ///     client.esp.integrations(&"clientId".to_string(), None).await;
    /// }
    /// ```
    pub async fn integrations(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<EspIntegrationsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/esp/integrations",
                    crate::path::segment(client_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// **Required scope:** `esp:read`
    ///
    /// # Arguments
    ///
    /// * `search` - Filter audiences by name. Matches across the whole account, not just one page.
    /// * `limit` - Maximum audiences to return (default 200, max 500).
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
    ///         .esp
    ///         .audiences(
    ///             &"clientId".to_string(),
    ///             &AudiencesQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn audiences(
        &self,
        client_id: &str,
        request: &AudiencesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<EspAudiencesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/esp/audiences",
                    crate::path::segment(client_id)
                ),
                None,
                QueryBuilder::new()
                    .string("espProvider", request.esp_provider.clone())
                    .string("search", request.search.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Use this to decide whether to update an existing ESP template or create a new one.
    ///
    /// **Required scope:** `esp:read`
    ///
    /// # Arguments
    ///
    /// * `template_id` - Repeat the parameter for each template: ?templateId=a&templateId=b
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
    ///         .esp
    ///         .exports(
    ///             &"clientId".to_string(),
    ///             &ExportsQueryRequest {
    ///                 template_id: vec![Some("templateId".to_string())],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn exports(
        &self,
        client_id: &str,
        request: &ExportsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<EspExportList, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/esp/exports",
                    crate::path::segment(client_id)
                ),
                None,
                QueryBuilder::new()
                    .string_array("templateId", request.template_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Compiles the template server-side at request time, so the export always reflects the current version.
    ///
    /// **Required scope:** `esp:export`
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
    ///         .esp
    ///         .export_template(
    ///             &"clientId".to_string(),
    ///             &EspExportTemplate {
    ///                 template_id: "templateId".to_string(),
    ///                 esp_provider: None,
    ///                 mode: None,
    ///                 editor_type: None,
    ///                 force_export: None,
    ///                 compliance_footer: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn export_template(
        &self,
        client_id: &str,
        request: &EspExportTemplate,
        options: Option<RequestOptions>,
    ) -> Result<EspExportResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/esp/export-template",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Syncs the template into the ESP first, so calling export-template beforehand is unnecessary. Creates a draft unless publishAfterCreate is true, which additionally requires the esp:send scope.
    ///
    /// **Required scope:** `esp:export`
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
    ///         .esp
    ///         .create_campaign(
    ///             &"clientId".to_string(),
    ///             &EspCreateCampaign {
    ///                 template_id: "templateId".to_string(),
    ///                 subject: "subject".to_string(),
    ///                 from_name: "fromName".to_string(),
    ///                 from_email: "fromEmail".to_string(),
    ///                 include_audience_ids: vec!["includeAudienceIds".to_string()],
    ///                 send_time_option: EspCreateCampaignSendTimeOption::Scheduled,
    ///                 esp_provider: None,
    ///                 preview_text: None,
    ///                 reply_to: None,
    ///                 exclude_audience_ids: None,
    ///                 scheduled_at: None,
    ///                 throttle_percentage: None,
    ///                 campaign_name: None,
    ///                 publish_after_create: None,
    ///                 use_smart_sending: None,
    ///                 editor_type: None,
    ///                 compliance_footer: None,
    ///                 campaign_format: None,
    ///                 audience_paths: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_campaign(
        &self,
        client_id: &str,
        request: &EspCreateCampaign,
        options: Option<RequestOptions>,
    ) -> Result<EspCampaignResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/esp/campaigns",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The brand's default sender first, then its saved senders, most recently used first. Pass one's fromName and fromEmail when creating a campaign; a new sender is saved to the brand when used.
    ///
    /// **Required scope:** `esp:read`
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
    ///     client.esp.senders(&"clientId".to_string(), None).await;
    /// }
    /// ```
    pub async fn senders(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<EspSendersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/esp/senders",
                    crate::path::segment(client_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// nexmail-made omnichannel campaigns that are still drafts, newest first, with their email paths.
    ///
    /// **Required scope:** `esp:read`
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
    ///         .esp
    ///         .omnichannel_drafts(
    ///             &"clientId".to_string(),
    ///             &OmnichannelDraftsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn omnichannel_drafts(
        &self,
        client_id: &str,
        request: &OmnichannelDraftsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<EspOmnichannelDraftsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/esp/omnichannel-drafts",
                    crate::path::segment(client_id)
                ),
                None,
                QueryBuilder::new()
                    .string("espProvider", request.esp_provider.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Adds one email with its own audience to a nexmail-made omnichannel campaign that is still a draft. Never schedules or sends; 409 OMNICHANNEL_NOT_DRAFT once the campaign has left draft.
    ///
    /// **Required scope:** `esp:export`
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
    ///         .esp
    ///         .add_omnichannel_path(
    ///             &"clientId".to_string(),
    ///             &"espCampaignId".to_string(),
    ///             &EspAddOmnichannelPath {
    ///                 template_id: "templateId".to_string(),
    ///                 include_audience_ids: vec!["includeAudienceIds".to_string()],
    ///                 esp_provider: None,
    ///                 name: None,
    ///                 subject: None,
    ///                 preview_text: None,
    ///                 exclude_audience_ids: None,
    ///                 editor_type: None,
    ///                 compliance_footer: None,
    ///                 mode: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn add_omnichannel_path(
        &self,
        client_id: &str,
        esp_campaign_id: &str,
        request: &EspAddOmnichannelPath,
        options: Option<RequestOptions>,
    ) -> Result<EspAddOmnichannelPathResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/esp/omnichannel-drafts/{}/paths",
                    crate::path::segment(client_id),
                    crate::path::segment(esp_campaign_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
