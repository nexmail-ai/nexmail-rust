pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct User {
    #[serde(rename = "userId")]
    #[serde(default)]
    pub user_id: String,
    #[serde(rename = "profileId")]
    #[serde(default)]
    pub profile_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The phones they are signed in on, seen last first; at most 50
    #[serde(default)]
    pub devices: Vec<UserDevice>,
}

impl User {
    pub fn builder() -> UserBuilder {
        <UserBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserBuilder {
    user_id: Option<String>,
    profile_id: Option<String>,
    email: Option<String>,
    devices: Option<Vec<UserDevice>>,
}

impl UserBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn profile_id(mut self, value: impl Into<String>) -> Self {
        self.profile_id = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn devices(mut self, value: Vec<UserDevice>) -> Self {
        self.devices = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`User`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](UserBuilder::user_id)
    /// - [`profile_id`](UserBuilder::profile_id)
    /// - [`devices`](UserBuilder::devices)
    pub fn build(self) -> Result<User, BuildError> {
        Ok(User {
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
            profile_id: self
                .profile_id
                .ok_or_else(|| BuildError::missing_field("profile_id"))?,
            email: self.email,
            devices: self
                .devices
                .ok_or_else(|| BuildError::missing_field("devices"))?,
        })
    }
}
