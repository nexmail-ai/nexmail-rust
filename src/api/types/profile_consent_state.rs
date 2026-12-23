pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfileConsentState {
    /// Email marketing consent as the profile holds it: 'subscribed' or 'unsubscribed' for consent nexmail recorded; profiles synced from a store or another ESP may carry that source's own value
    #[serde(default)]
    pub state: String,
    /// single_opt_in or double_opt_in, when known
    #[serde(rename = "optInLevel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opt_in_level: Option<String>,
    #[serde(rename = "updatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub updated_at: Option<DateTime<FixedOffset>>,
}

impl ProfileConsentState {
    pub fn builder() -> ProfileConsentStateBuilder {
        <ProfileConsentStateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileConsentStateBuilder {
    state: Option<String>,
    opt_in_level: Option<String>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl ProfileConsentStateBuilder {
    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn opt_in_level(mut self, value: impl Into<String>) -> Self {
        self.opt_in_level = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileConsentState`].
    /// This method will fail if any of the following fields are not set:
    /// - [`state`](ProfileConsentStateBuilder::state)
    pub fn build(self) -> Result<ProfileConsentState, BuildError> {
        Ok(ProfileConsentState {
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
            opt_in_level: self.opt_in_level,
            updated_at: self.updated_at,
        })
    }
}
