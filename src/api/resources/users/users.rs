use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct UsersClient {
    pub http_client: HttpClient,
}

impl UsersClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// For bringing your users over. Each is saved as in PUT /users/{userId}, and one that cannot be does not stop the others: it has an error in the answer.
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
    ///         .users
    ///         .save_batch(
    ///             &"clientId".to_string(),
    ///             &UsersBatchInput {
    ///                 users: vec![UserBatchItem {
    ///                     user_id: "userId".to_string(),
    ///                     ..Default::default()
    ///                 }],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn save_batch(
        &self,
        client_id: &str,
        request: &UsersBatchInput,
        options: Option<RequestOptions>,
    ) -> Result<UsersBatchResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v1/public/brands/{}/users/batch",
                    crate::path::segment(client_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The person with this user ID: their address and the phones they are signed in on, with whether a push would show on each. GET /profiles/{profileId} has the rest.
    ///
    /// **Required scope:** `profiles:read`
    ///
    /// # Arguments
    ///
    /// * `user_id` - Your own ID for this person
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
    ///         .users
    ///         .get(&"clientId".to_string(), &"userId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        client_id: &str,
        user_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<UserResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v1/public/brands/{}/users/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(user_id)
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Stores what your server knows about the person with this user ID; a field you leave out is left as it is, and properties merge into the existing ones. A new user ID with an email joins the person who has that address, unless that person already has another user ID. Optional: signing in from your app, and sending with a userId and an email, create the user too. It never changes email consent.
    ///
    /// **Required scope:** `profiles:write`
    ///
    /// # Arguments
    ///
    /// * `user_id` - Your own ID for this person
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
    ///         .users
    ///         .save(
    ///             &"clientId".to_string(),
    ///             &"userId".to_string(),
    ///             &UserInput {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn save(
        &self,
        client_id: &str,
        user_id: &str,
        request: &UserInput,
        options: Option<RequestOptions>,
    ) -> Result<SavedUserResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!(
                    "api/v1/public/brands/{}/users/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(user_id)
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Erases the person, for when they delete their account: as DELETE /profiles/{profileId}, and it cannot be undone. Their phones stop getting pushes, messages still waiting are not sent, and the content of sent ones is deleted. Everyone in the brand with the same email address counts as the same person. Follow it with GET /privacy-requests/{requestId}.
    ///
    /// **Required scope:** `profiles:delete`
    ///
    /// # Arguments
    ///
    /// * `user_id` - Your own ID for this person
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
    ///         .users
    ///         .delete(&"clientId".to_string(), &"userId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        client_id: &str,
        user_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<PrivacyRequestResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!(
                    "api/v1/public/brands/{}/users/{}",
                    crate::path::segment(client_id),
                    crate::path::segment(user_id)
                ),
                None,
                None,
                options,
            )
            .await
    }
}
