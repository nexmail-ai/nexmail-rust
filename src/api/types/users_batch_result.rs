pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsersBatchResult {
    /// One per user, in your order
    #[serde(default)]
    pub users: Vec<UserBatchResult>,
}

impl UsersBatchResult {
    pub fn builder() -> UsersBatchResultBuilder {
        <UsersBatchResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsersBatchResultBuilder {
    users: Option<Vec<UserBatchResult>>,
}

impl UsersBatchResultBuilder {
    pub fn users(mut self, value: Vec<UserBatchResult>) -> Self {
        self.users = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsersBatchResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`users`](UsersBatchResultBuilder::users)
    pub fn build(self) -> Result<UsersBatchResult, BuildError> {
        Ok(UsersBatchResult {
            users: self
                .users
                .ok_or_else(|| BuildError::missing_field("users"))?,
        })
    }
}
