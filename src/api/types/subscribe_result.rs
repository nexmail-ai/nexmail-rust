pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SubscribeResult {
    #[serde(rename = "profileId")]
    #[serde(default)]
    pub profile_id: String,
    /// pending: the list uses double opt-in, and the person is subscribed only once they confirm from the email nexmail sends them.
    #[serde(default)]
    pub status: SubscribeStatus,
    /// True when this call queued a double opt-in confirmation email. False for single opt-in lists, for a confirmation already sent in the last 24 hours, and for a suppressed address (never mailed).
    #[serde(rename = "confirmationSent")]
    #[serde(default)]
    pub confirmation_sent: bool,
    /// True when the address still cannot be mailed (hard bounce, spam complaint, or a manual or imported suppression). The membership and consent are recorded either way.
    #[serde(default)]
    pub suppressed: bool,
    /// Why the address is suppressed, when it is
    #[serde(rename = "suppressionReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppression_reason: Option<String>,
}

impl SubscribeResult {
    pub fn builder() -> SubscribeResultBuilder {
        <SubscribeResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscribeResultBuilder {
    profile_id: Option<String>,
    status: Option<SubscribeStatus>,
    confirmation_sent: Option<bool>,
    suppressed: Option<bool>,
    suppression_reason: Option<String>,
}

impl SubscribeResultBuilder {
    pub fn profile_id(mut self, value: impl Into<String>) -> Self {
        self.profile_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: SubscribeStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn confirmation_sent(mut self, value: bool) -> Self {
        self.confirmation_sent = Some(value);
        self
    }

    pub fn suppressed(mut self, value: bool) -> Self {
        self.suppressed = Some(value);
        self
    }

    pub fn suppression_reason(mut self, value: impl Into<String>) -> Self {
        self.suppression_reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscribeResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`profile_id`](SubscribeResultBuilder::profile_id)
    /// - [`status`](SubscribeResultBuilder::status)
    /// - [`confirmation_sent`](SubscribeResultBuilder::confirmation_sent)
    /// - [`suppressed`](SubscribeResultBuilder::suppressed)
    pub fn build(self) -> Result<SubscribeResult, BuildError> {
        Ok(SubscribeResult {
            profile_id: self
                .profile_id
                .ok_or_else(|| BuildError::missing_field("profile_id"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            confirmation_sent: self
                .confirmation_sent
                .ok_or_else(|| BuildError::missing_field("confirmation_sent"))?,
            suppressed: self
                .suppressed
                .ok_or_else(|| BuildError::missing_field("suppressed"))?,
            suppression_reason: self.suppression_reason,
        })
    }
}
