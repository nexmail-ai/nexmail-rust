pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfileResult {
    #[serde(rename = "profileId")]
    #[serde(default)]
    pub profile_id: String,
    /// True when this call created the profile
    #[serde(default)]
    pub created: bool,
    /// Property keys that were not stored because they are reserved profile fields (email, phone, phone_number, first_name, last_name, $-prefixed); empty when none
    #[serde(rename = "ignoredKeys")]
    #[serde(default)]
    pub ignored_keys: Vec<String>,
}

impl ProfileResult {
    pub fn builder() -> ProfileResultBuilder {
        <ProfileResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileResultBuilder {
    profile_id: Option<String>,
    created: Option<bool>,
    ignored_keys: Option<Vec<String>>,
}

impl ProfileResultBuilder {
    pub fn profile_id(mut self, value: impl Into<String>) -> Self {
        self.profile_id = Some(value.into());
        self
    }

    pub fn created(mut self, value: bool) -> Self {
        self.created = Some(value);
        self
    }

    pub fn ignored_keys(mut self, value: Vec<String>) -> Self {
        self.ignored_keys = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`profile_id`](ProfileResultBuilder::profile_id)
    /// - [`created`](ProfileResultBuilder::created)
    /// - [`ignored_keys`](ProfileResultBuilder::ignored_keys)
    pub fn build(self) -> Result<ProfileResult, BuildError> {
        Ok(ProfileResult {
            profile_id: self
                .profile_id
                .ok_or_else(|| BuildError::missing_field("profile_id"))?,
            created: self
                .created
                .ok_or_else(|| BuildError::missing_field("created"))?,
            ignored_keys: self
                .ignored_keys
                .ok_or_else(|| BuildError::missing_field("ignored_keys"))?,
        })
    }
}
