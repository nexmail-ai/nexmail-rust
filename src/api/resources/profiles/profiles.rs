use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ProfilesClient {
    pub http_client: HttpClient,
}

impl ProfilesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Every profile of the brand with this exact address (case-insensitive), with custom properties, email consent, suppression and list memberships. A brand can hold one person as several profiles (a store, an ESP and nexmail each write their own row); they are returned oldest first, and the list is empty when there is none. Requires the brand to send through nexmail: 403 NATIVE_SENDING_DISABLED when the organization does not, 404 when the brand has no sending domain set up.
    ///
    /// **Required scope:** `profiles:read`
    ///
    /// # Arguments
    ///
    /// * `email` - Exact address, matched case-insensitively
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
    ///         .profiles
    ///         .find_by_email(
    ///             &"clientId".to_string(),
    ///             &FindByEmailQueryRequest {
    ///                 email: "email".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn find_by_email(
        &self,
        client_id: &str,
        request: &FindByEmailQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProfilesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/profiles",
                    crate::path::segment(client_id)
                ),
                None,
                QueryBuilder::new()
                    .string("email", request.email.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Upserts on externalId when given, else on email (case-insensitive), within the brand. Names are set when given; properties merge into the existing ones. Requires the brand to send through nexmail: 403 NATIVE_SENDING_DISABLED when the organization does not, 404 when the brand has no sending domain set up.
    ///
    /// **Required scope:** `profiles:write`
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
    ///         .profiles
    ///         .upsert(
    ///             &"clientId".to_string(),
    ///             &ProfileInput {
    ///                 email: "email".to_string(),
    ///                 external_id: None,
    ///                 first_name: None,
    ///                 last_name: None,
    ///                 properties: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn upsert(
        &self,
        client_id: &str,
        request: &ProfileInput,
        options: Option<RequestOptions>,
    ) -> Result<ProfileResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/profiles",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// One profile by its nexmail id: identifiers, names, custom properties, email consent, the suppression that blocks its address (if any) and its memberships of the brand's lists. 404 when the profile is not the brand's.
    ///
    /// **Required scope:** `profiles:read`
    ///
    /// # Arguments
    ///
    /// * `profile_id` - The profile id nexmail returned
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
    ///         .profiles
    ///         .get(&"clientId".to_string(), &"profileId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        client_id: &str,
        profile_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ProfileDetailResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/profiles/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(profile_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Erases the person this profile belongs to from the brand: the profile and every other profile of the brand with the same address, their identities, list memberships, consent records, flow runs and send history links, at once. Their events are deleted asynchronously, about 15 to 20 minutes later (ClickHouse rows are hidden from every read when that step runs and physically removed at the next merge of their parts); poll GET /privacy-requests/{requestId}. The address is kept only as a one-way hash, as an unsubscribe, so nexmail never mails the person again (from an import, a sync or an old send); a new signup by the person is new consent and lifts it. Daily metric counts keep the person's contribution, with no identifier. Other brands' data is never touched. Irreversible. This erases what nexmail holds: a full erasure also needs the person deleted in the brand's store (Shopify) and in Klaviyo, or their next sync brings the profile back; the tombstone still stops mail if it does. 404 when the profile is not the brand's.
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
    ///         .profiles
    ///         .delete(&"clientId".to_string(), &"profileId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        client_id: &str,
        profile_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<PrivacyRequestResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!(
                    "api/v1/public/brands/{}/profiles/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(profile_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Brand-wide email unsubscribe, as the unsubscribe link in an email does: the profile leaves every list of the brand (pending signups included), its email consent becomes unsubscribed, its address is suppressed for the brand, and a consent record is written for each change. Only a new subscribe (a signup, or POST /lists/{listId}/subscribe) brings it back. already_unsubscribed means nothing changed. 404 when the profile is not the brand's.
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
    ///         .profiles
    ///         .unsubscribe(
    ///             &"clientId".to_string(),
    ///             &"profileId".to_string(),
    ///             &ProfileConsentChange {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn unsubscribe(
        &self,
        client_id: &str,
        profile_id: &str,
        request: &ProfileConsentChange,
        options: Option<RequestOptions>,
    ) -> Result<ProfileUnsubscribeResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/profiles/{}/unsubscribe",
                    crate::path::segment(client_id),
                    crate::path::segment(profile_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Manual suppression: the address is never mailed by the brand again, whatever its list memberships, and a signup does not lift it (only the brand can, in the dashboard). Upgrades an earlier unsubscribe; a complaint, an imported or a manual suppression is left as it is and reported as already_suppressed. Writes a consent record when it changes something. 404 when the profile is not the brand's, 422 when it has no email address.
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
    ///         .profiles
    ///         .suppress(
    ///             &"clientId".to_string(),
    ///             &"profileId".to_string(),
    ///             &ProfileConsentChange {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn suppress(
        &self,
        client_id: &str,
        profile_id: &str,
        request: &ProfileConsentChange,
        options: Option<RequestOptions>,
    ) -> Result<ProfileSuppressResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/profiles/{}/suppress",
                    crate::path::segment(client_id),
                    crate::path::segment(profile_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Sets (null removes) custom properties on one profile by its nexmail id (the profileId a create or update returned). Values are checked against the brand's property catalog types, leniently; unknown keys are accepted and added to the catalog. Reserved keys (email, phone, phone_number, first_name, last_name, $-prefixed) are ignored and listed in ignoredKeys. 404 when the profile is not the brand's. 422 when a value does not fit its property's type, a key holds ] or |, or the profile would pass 200 keys or 32 KB.
    ///
    /// **Required scope:** `profiles:write`
    ///
    /// # Arguments
    ///
    /// * `profile_id` - The profile id nexmail returned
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
    ///         .profiles
    ///         .update_properties(
    ///             &"clientId".to_string(),
    ///             &"profileId".to_string(),
    ///             &ProfilePropertiesInput {
    ///                 properties: HashMap::from([("key".to_string(), serde_json::json!("value"))]),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_properties(
        &self,
        client_id: &str,
        profile_id: &str,
        request: &ProfilePropertiesInput,
        options: Option<RequestOptions>,
    ) -> Result<ProfilePropertiesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!(
                    "api/v1/public/brands/{}/profiles/{}/properties",
                    crate::path::segment(client_id),
                    crate::path::segment(profile_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
