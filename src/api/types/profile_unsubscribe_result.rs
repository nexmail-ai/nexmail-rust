pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProfileUnsubscribeResult {
    /// already_unsubscribed: nothing changed and no consent record was written
    #[serde(default)]
    pub status: ProfileUnsubscribeStatus,
    /// Lists the profile left in this call
    #[serde(rename = "listsLeft")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub lists_left: f64,
}

impl ProfileUnsubscribeResult {
    pub fn builder() -> ProfileUnsubscribeResultBuilder {
        <ProfileUnsubscribeResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileUnsubscribeResultBuilder {
    status: Option<ProfileUnsubscribeStatus>,
    lists_left: Option<f64>,
}

impl ProfileUnsubscribeResultBuilder {
    pub fn status(mut self, value: ProfileUnsubscribeStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn lists_left(mut self, value: f64) -> Self {
        self.lists_left = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileUnsubscribeResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](ProfileUnsubscribeResultBuilder::status)
    /// - [`lists_left`](ProfileUnsubscribeResultBuilder::lists_left)
    pub fn build(self) -> Result<ProfileUnsubscribeResult, BuildError> {
        Ok(ProfileUnsubscribeResult {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            lists_left: self
                .lists_left
                .ok_or_else(|| BuildError::missing_field("lists_left"))?,
        })
    }
}
