pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UsersBatchInput {
    #[serde(default)]
    pub users: Vec<UserBatchItem>,
}

impl UsersBatchInput {
    pub fn builder() -> UsersBatchInputBuilder {
        <UsersBatchInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsersBatchInputBuilder {
    users: Option<Vec<UserBatchItem>>,
}

impl UsersBatchInputBuilder {
    pub fn users(mut self, value: Vec<UserBatchItem>) -> Self {
        self.users = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsersBatchInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`users`](UsersBatchInputBuilder::users)
    pub fn build(self) -> Result<UsersBatchInput, BuildError> {
        Ok(UsersBatchInput {
            users: self
                .users
                .ok_or_else(|| BuildError::missing_field("users"))?,
        })
    }
}
