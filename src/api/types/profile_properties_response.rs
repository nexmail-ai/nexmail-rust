pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProfilePropertiesResponse {
    #[serde(default)]
    pub data: ProfilePropertiesResult,
}

impl ProfilePropertiesResponse {
    pub fn builder() -> ProfilePropertiesResponseBuilder {
        <ProfilePropertiesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfilePropertiesResponseBuilder {
    data: Option<ProfilePropertiesResult>,
}

impl ProfilePropertiesResponseBuilder {
    pub fn data(mut self, value: ProfilePropertiesResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfilePropertiesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ProfilePropertiesResponseBuilder::data)
    pub fn build(self) -> Result<ProfilePropertiesResponse, BuildError> {
        Ok(ProfilePropertiesResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
