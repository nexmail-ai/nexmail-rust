pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProfileInput {
    #[serde(default)]
    pub email: String,
    /// Your id for this person. Profiles match on it first, then on email. Unique per brand.
    #[serde(rename = "externalId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Custom properties, merged into the profile's existing ones; null removes a key. Values are text, numbers, booleans or lists of text. At most 100 keys per request; a profile holds at most 200 keys and 32 KB. Reserved keys (email, phone, phone_number, first_name, last_name, and $-prefixed keys) are not stored as properties: they are ignored and listed in the response's ignoredKeys. New keys join the brand's property catalog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<HashMap<String, serde_json::Value>>,
}

impl ProfileInput {
    pub fn builder() -> ProfileInputBuilder {
        <ProfileInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileInputBuilder {
    email: Option<String>,
    external_id: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    properties: Option<HashMap<String, serde_json::Value>>,
}

impl ProfileInputBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    pub fn properties(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.properties = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](ProfileInputBuilder::email)
    pub fn build(self) -> Result<ProfileInput, BuildError> {
        Ok(ProfileInput {
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            external_id: self.external_id,
            first_name: self.first_name,
            last_name: self.last_name,
            properties: self.properties,
        })
    }
}
