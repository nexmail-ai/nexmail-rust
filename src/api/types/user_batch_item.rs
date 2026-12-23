pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserBatchItem {
    /// Where their email goes when you send by userId alone. For someone who is also a customer of your connected store, the address the store has is kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Custom properties, merged into the profile's existing ones; null removes a key. Values are text, numbers, booleans or lists of text. At most 100 keys per request; a profile holds at most 200 keys and 32 KB. Reserved keys (email, phone, phone_number, first_name, last_name, and $-prefixed keys) are not stored as properties: they are ignored and listed in the response's ignoredKeys. New keys join the brand's property catalog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<HashMap<String, serde_json::Value>>,
    /// Your own ID for this person
    #[serde(rename = "userId")]
    #[serde(default)]
    pub user_id: String,
}

impl UserBatchItem {
    pub fn builder() -> UserBatchItemBuilder {
        <UserBatchItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserBatchItemBuilder {
    email: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    properties: Option<HashMap<String, serde_json::Value>>,
    user_id: Option<String>,
}

impl UserBatchItemBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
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

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UserBatchItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](UserBatchItemBuilder::user_id)
    pub fn build(self) -> Result<UserBatchItem, BuildError> {
        Ok(UserBatchItem {
            email: self.email,
            first_name: self.first_name,
            last_name: self.last_name,
            properties: self.properties,
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
        })
    }
}
