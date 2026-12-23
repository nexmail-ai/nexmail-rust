pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProfilesResponse {
    #[serde(default)]
    pub data: Profiles,
}

impl ProfilesResponse {
    pub fn builder() -> ProfilesResponseBuilder {
        <ProfilesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfilesResponseBuilder {
    data: Option<Profiles>,
}

impl ProfilesResponseBuilder {
    pub fn data(mut self, value: Profiles) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfilesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ProfilesResponseBuilder::data)
    pub fn build(self) -> Result<ProfilesResponse, BuildError> {
        Ok(ProfilesResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
