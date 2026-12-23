pub use crate::prelude::*;

/// Query parameters for findByEmail
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FindByEmailQueryRequest {
    /// Exact address, matched case-insensitively
    #[serde(default)]
    pub email: String,
}

impl FindByEmailQueryRequest {
    pub fn builder() -> FindByEmailQueryRequestBuilder {
        <FindByEmailQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FindByEmailQueryRequestBuilder {
    email: Option<String>,
}

impl FindByEmailQueryRequestBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FindByEmailQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](FindByEmailQueryRequestBuilder::email)
    pub fn build(self) -> Result<FindByEmailQueryRequest, BuildError> {
        Ok(FindByEmailQueryRequest {
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
        })
    }
}
