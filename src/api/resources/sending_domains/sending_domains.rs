use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct SendingDomainsClient {
    pub http_client: HttpClient,
}

impl SendingDomainsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// The domain, sender, verification status and sending state, with the DNS records to add and each record's status as of the last check, and whether a DMARC record covers the domain (its own, inherited from the organizational domain, or missing). sendingDomain is null until one is set up. 403 NATIVE_SENDING_DISABLED when the brand does not send through nexmail; 404 not_found for a brand the key cannot reach.
    ///
    /// **Required scope:** `domains:read` or `domains:write`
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
    ///         .sending_domains
    ///         .get_sending_domain(&"clientId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_sending_domain(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SendingDomainResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/sending-domain",
                    crate::path::segment(client_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Sets up the domain and sender and returns the DNS records to add: one DKIM TXT record, an MX and an SPF TXT record at send.<domain>, and a recommended DMARC TXT record (skip it when the domain or its parent already has one; two DMARC records break both). Idempotent: the same domain again keeps its DKIM key and verification and updates the sender. A different domain replaces the current one and restarts verification. Verification then runs on its own every five minutes for 72 hours; POST /sending-domain/verify checks now. Errors: 400 invalid_request (details.reason invalid_domain or invalid_sender), 409 conflict (details.reason sending_domain_taken when another brand uses the domain, sends_in_progress when changing the domain while sends are queued), 503 service_unavailable (details.reason sending_domain_provider_error). Changes need the domains:write scope and a key minted by a member allowed to manage domains (403 forbidden otherwise). 403 NATIVE_SENDING_DISABLED when the brand does not send through nexmail; 404 not_found for a brand the key cannot reach.
    ///
    /// **Required scope:** `domains:write`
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
    ///         .sending_domains
    ///         .set_up_sending_domain(
    ///             &"clientId".to_string(),
    ///             &SetupSendingDomain {
    ///                 domain: "domain".to_string(),
    ///                 from_address: "fromAddress".to_string(),
    ///                 from_name: "fromName".to_string(),
    ///                 reply_to: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn set_up_sending_domain(
        &self,
        client_id: &str,
        request: &SetupSendingDomain,
        options: Option<RequestOptions>,
    ) -> Result<SendingDomainResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!(
                    "api/v1/public/brands/{}/sending-domain",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Checks every record now and returns each one's status, plus the DMARC lookup. A failed domain starts over with a fresh 72 hours. Checks within 20 seconds of the last one return that result. DMARC never holds verification back. Errors: 404 not_found (details.reason sending_domain_not_found), 503 service_unavailable (details.reason sending_domain_provider_error). Changes need the domains:write scope and a key minted by a member allowed to manage domains (403 forbidden otherwise). 403 NATIVE_SENDING_DISABLED when the brand does not send through nexmail; 404 not_found for a brand the key cannot reach.
    ///
    /// **Required scope:** `domains:write`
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
    ///         .sending_domains
    ///         .verify_sending_domain(&"clientId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn verify_sending_domain(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SendingDomainResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/sending-domain/verify",
                    crate::path::segment(client_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Whether custom click tracking domains are offered (available), the CNAME target, the suggested host (click.<sending domain>), the host links use right now, and the domain with its status, the record to add and what is wrong when it is stuck. A pending domain is checked again when last checked over a minute ago. 403 NATIVE_SENDING_DISABLED when the brand does not send through nexmail; 404 not_found for a brand the key cannot reach.
    ///
    /// **Required scope:** `domains:read` or `domains:write`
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
    ///         .sending_domains
    ///         .get_click_tracking_domain(&"clientId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_click_tracking_domain(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ClickTrackingStateResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/click-tracking-domain",
                    crate::path::segment(client_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Needs a verified sending domain. Uses click.<sending domain> unless another subdomain is given; idempotent for the same host. Returns the one CNAME record to add. It must be DNS only (not proxied), and CAA records, if the domain has any, must allow amazon.com. Links switch over only after DNS, the certificate and an HTTPS check pass, within 72 hours. Errors: 400 invalid_request (details.reason invalid_hostname), 404 not_found (details.reason sending_domain_not_found), 409 conflict (details.reason sending_domain_not_verified, click_tracking_domain_exists or click_tracking_domain_taken), 503 service_unavailable (details.reason click_tracking_unavailable where the feature is not offered). Changes need the domains:write scope and a key minted by a member allowed to manage domains (403 forbidden otherwise). 403 NATIVE_SENDING_DISABLED when the brand does not send through nexmail; 404 not_found for a brand the key cannot reach.
    ///
    /// **Required scope:** `domains:write`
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
    ///         .sending_domains
    ///         .set_up_click_tracking_domain(
    ///             &"clientId".to_string(),
    ///             &SetupClickTrackingDomain {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn set_up_click_tracking_domain(
        &self,
        client_id: &str,
        request: &SetupClickTrackingDomain,
        options: Option<RequestOptions>,
    ) -> Result<ClickTrackingDomainResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!(
                    "api/v1/public/brands/{}/click-tracking-domain",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Links and opens in new mail go back to the default tracking domain first, then the domain is marked removed. Links in mail already sent keep working. Returns the domain with status removed (or removing while the switch back is retried). Errors: 404 not_found (details.reason click_tracking_domain_not_found), 503 service_unavailable (details.reason click_tracking_unavailable, or click_tracking_reset_failed when the switch back failed; it is retried). Changes need the domains:write scope and a key minted by a member allowed to manage domains (403 forbidden otherwise). 403 NATIVE_SENDING_DISABLED when the brand does not send through nexmail; 404 not_found for a brand the key cannot reach.
    ///
    /// **Required scope:** `domains:write`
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
    ///         .sending_domains
    ///         .remove_click_tracking_domain(&"clientId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn remove_click_tracking_domain(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ClickTrackingDomainResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!(
                    "api/v1/public/brands/{}/click-tracking-domain",
                    crate::path::segment(client_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Moves a pending domain along without waiting for the five-minute check. A failed domain starts over with a fresh 72 hours; an active one runs its HTTPS check. Errors: 404 not_found (details.reason click_tracking_domain_not_found), 503 service_unavailable (details.reason click_tracking_unavailable). Changes need the domains:write scope and a key minted by a member allowed to manage domains (403 forbidden otherwise). 403 NATIVE_SENDING_DISABLED when the brand does not send through nexmail; 404 not_found for a brand the key cannot reach.
    ///
    /// **Required scope:** `domains:write`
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
    ///         .sending_domains
    ///         .recheck_click_tracking_domain(&"clientId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn recheck_click_tracking_domain(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ClickTrackingDomainResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/click-tracking-domain/recheck",
                    crate::path::segment(client_id)
                ),
                None,
                None,
                options,
            )
            .await
    }
}
