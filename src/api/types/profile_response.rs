pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfileResponse {
    #[serde(default)]
    pub data: ProfileResult,
}

impl ProfileResponse {
    pub fn builder() -> ProfileResponseBuilder {
        <ProfileResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileResponseBuilder {
    data: Option<ProfileResult>,
}

impl ProfileResponseBuilder {
    pub fn data(mut self, value: ProfileResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ProfileResponseBuilder::data)
    pub fn build(self) -> Result<ProfileResponse, BuildError> {
        Ok(ProfileResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
