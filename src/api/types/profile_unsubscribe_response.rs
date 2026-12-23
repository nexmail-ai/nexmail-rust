pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProfileUnsubscribeResponse {
    pub data: ProfileUnsubscribeResult,
}

impl ProfileUnsubscribeResponse {
    pub fn builder() -> ProfileUnsubscribeResponseBuilder {
        <ProfileUnsubscribeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileUnsubscribeResponseBuilder {
    data: Option<ProfileUnsubscribeResult>,
}

impl ProfileUnsubscribeResponseBuilder {
    pub fn data(mut self, value: ProfileUnsubscribeResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileUnsubscribeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ProfileUnsubscribeResponseBuilder::data)
    pub fn build(self) -> Result<ProfileUnsubscribeResponse, BuildError> {
        Ok(ProfileUnsubscribeResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
