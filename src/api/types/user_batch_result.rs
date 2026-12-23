pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserBatchResult {
    #[serde(rename = "userId")]
    #[serde(default)]
    pub user_id: String,
    /// Null with an error
    #[serde(rename = "profileId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
    #[serde(rename = "ignoredKeys")]
    #[serde(default)]
    pub ignored_keys: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<UserProblem>,
}

impl UserBatchResult {
    pub fn builder() -> UserBatchResultBuilder {
        <UserBatchResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserBatchResultBuilder {
    user_id: Option<String>,
    profile_id: Option<String>,
    ignored_keys: Option<Vec<String>>,
    error: Option<UserProblem>,
}

impl UserBatchResultBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn profile_id(mut self, value: impl Into<String>) -> Self {
        self.profile_id = Some(value.into());
        self
    }

    pub fn ignored_keys(mut self, value: Vec<String>) -> Self {
        self.ignored_keys = Some(value);
        self
    }

    pub fn error(mut self, value: UserProblem) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserBatchResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](UserBatchResultBuilder::user_id)
    /// - [`ignored_keys`](UserBatchResultBuilder::ignored_keys)
    pub fn build(self) -> Result<UserBatchResult, BuildError> {
        Ok(UserBatchResult {
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
            profile_id: self.profile_id,
            ignored_keys: self
                .ignored_keys
                .ok_or_else(|| BuildError::missing_field("ignored_keys"))?,
            error: self.error,
        })
    }
}
