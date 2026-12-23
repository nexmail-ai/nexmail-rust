pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SavedUser {
    #[serde(rename = "userId")]
    #[serde(default)]
    pub user_id: String,
    /// nexmail's id for the person
    #[serde(rename = "profileId")]
    #[serde(default)]
    pub profile_id: String,
    /// Reserved property keys (email, first_name and so on) that were not stored
    #[serde(rename = "ignoredKeys")]
    #[serde(default)]
    pub ignored_keys: Vec<String>,
}

impl SavedUser {
    pub fn builder() -> SavedUserBuilder {
        <SavedUserBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SavedUserBuilder {
    user_id: Option<String>,
    profile_id: Option<String>,
    ignored_keys: Option<Vec<String>>,
}

impl SavedUserBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn profile_id(mut self, value: impl Into<String>) -> Self {
        self.profile_id = Some(value.into());
        self
    }

    pub fn ignored_keys(mut self, value: Vec<String>) -> Self {
        self.ignored_keys = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SavedUser`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](SavedUserBuilder::user_id)
    /// - [`profile_id`](SavedUserBuilder::profile_id)
    /// - [`ignored_keys`](SavedUserBuilder::ignored_keys)
    pub fn build(self) -> Result<SavedUser, BuildError> {
        Ok(SavedUser {
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
            profile_id: self
                .profile_id
                .ok_or_else(|| BuildError::missing_field("profile_id"))?,
            ignored_keys: self
                .ignored_keys
                .ok_or_else(|| BuildError::missing_field("ignored_keys"))?,
        })
    }
}
