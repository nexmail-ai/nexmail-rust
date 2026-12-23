pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsersBatchResponse {
    #[serde(default)]
    pub data: UsersBatchResult,
}

impl UsersBatchResponse {
    pub fn builder() -> UsersBatchResponseBuilder {
        <UsersBatchResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsersBatchResponseBuilder {
    data: Option<UsersBatchResult>,
}

impl UsersBatchResponseBuilder {
    pub fn data(mut self, value: UsersBatchResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsersBatchResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](UsersBatchResponseBuilder::data)
    pub fn build(self) -> Result<UsersBatchResponse, BuildError> {
        Ok(UsersBatchResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
