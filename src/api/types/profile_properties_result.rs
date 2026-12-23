pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProfilePropertiesResult {
    #[serde(rename = "profileId")]
    #[serde(default)]
    pub profile_id: String,
    /// Keys whose value changed
    #[serde(default)]
    pub changed: Vec<String>,
    /// The profile's custom properties after the update
    #[serde(default)]
    pub properties: HashMap<String, serde_json::Value>,
    /// Property keys that were not stored because they are reserved profile fields (email, phone, phone_number, first_name, last_name, $-prefixed); empty when none
    #[serde(rename = "ignoredKeys")]
    #[serde(default)]
    pub ignored_keys: Vec<String>,
}

impl ProfilePropertiesResult {
    pub fn builder() -> ProfilePropertiesResultBuilder {
        <ProfilePropertiesResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfilePropertiesResultBuilder {
    profile_id: Option<String>,
    changed: Option<Vec<String>>,
    properties: Option<HashMap<String, serde_json::Value>>,
    ignored_keys: Option<Vec<String>>,
}

impl ProfilePropertiesResultBuilder {
    pub fn profile_id(mut self, value: impl Into<String>) -> Self {
        self.profile_id = Some(value.into());
        self
    }

    pub fn changed(mut self, value: Vec<String>) -> Self {
        self.changed = Some(value);
        self
    }

    pub fn properties(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.properties = Some(value);
        self
    }

    pub fn ignored_keys(mut self, value: Vec<String>) -> Self {
        self.ignored_keys = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfilePropertiesResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`profile_id`](ProfilePropertiesResultBuilder::profile_id)
    /// - [`changed`](ProfilePropertiesResultBuilder::changed)
    /// - [`properties`](ProfilePropertiesResultBuilder::properties)
    /// - [`ignored_keys`](ProfilePropertiesResultBuilder::ignored_keys)
    pub fn build(self) -> Result<ProfilePropertiesResult, BuildError> {
        Ok(ProfilePropertiesResult {
            profile_id: self
                .profile_id
                .ok_or_else(|| BuildError::missing_field("profile_id"))?,
            changed: self
                .changed
                .ok_or_else(|| BuildError::missing_field("changed"))?,
            properties: self
                .properties
                .ok_or_else(|| BuildError::missing_field("properties"))?,
            ignored_keys: self
                .ignored_keys
                .ok_or_else(|| BuildError::missing_field("ignored_keys"))?,
        })
    }
}
