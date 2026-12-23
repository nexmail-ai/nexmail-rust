pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProfileSuppressResponse {
    pub data: ProfileSuppressResult,
}

impl ProfileSuppressResponse {
    pub fn builder() -> ProfileSuppressResponseBuilder {
        <ProfileSuppressResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileSuppressResponseBuilder {
    data: Option<ProfileSuppressResult>,
}

impl ProfileSuppressResponseBuilder {
    pub fn data(mut self, value: ProfileSuppressResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileSuppressResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ProfileSuppressResponseBuilder::data)
    pub fn build(self) -> Result<ProfileSuppressResponse, BuildError> {
        Ok(ProfileSuppressResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
