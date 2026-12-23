pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProfileSuppressResult {
    /// already_suppressed: the address already had a weightier or equal suppression; nothing was written
    #[serde(default)]
    pub status: SuppressStatus,
    /// The suppression now in force for the brand
    #[serde(default)]
    pub reason: SuppressionReason,
}

impl ProfileSuppressResult {
    pub fn builder() -> ProfileSuppressResultBuilder {
        <ProfileSuppressResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileSuppressResultBuilder {
    status: Option<SuppressStatus>,
    reason: Option<SuppressionReason>,
}

impl ProfileSuppressResultBuilder {
    pub fn status(mut self, value: SuppressStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn reason(mut self, value: SuppressionReason) -> Self {
        self.reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileSuppressResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](ProfileSuppressResultBuilder::status)
    /// - [`reason`](ProfileSuppressResultBuilder::reason)
    pub fn build(self) -> Result<ProfileSuppressResult, BuildError> {
        Ok(ProfileSuppressResult {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            reason: self
                .reason
                .ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
