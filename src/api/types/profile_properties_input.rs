pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProfilePropertiesInput {
    /// Properties to set (null removes a key), at most 100. A key the brand's property catalog has must fit its type, leniently: "42" is a number, "yes" / "no" a boolean, an ISO 8601 date or an epoch number a date, comma separated text a list; a value that does not fit is refused with 422 (details name each key). An unknown key is accepted and joins the catalog with the type its value suggests. Reserved keys (email, phone, phone_number, first_name, last_name, $-prefixed) are ignored and listed in ignoredKeys; keys holding ] or | are refused with 422.
    #[serde(default)]
    pub properties: HashMap<String, serde_json::Value>,
}

impl ProfilePropertiesInput {
    pub fn builder() -> ProfilePropertiesInputBuilder {
        <ProfilePropertiesInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfilePropertiesInputBuilder {
    properties: Option<HashMap<String, serde_json::Value>>,
}

impl ProfilePropertiesInputBuilder {
    pub fn properties(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.properties = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfilePropertiesInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`properties`](ProfilePropertiesInputBuilder::properties)
    pub fn build(self) -> Result<ProfilePropertiesInput, BuildError> {
        Ok(ProfilePropertiesInput {
            properties: self
                .properties
                .ok_or_else(|| BuildError::missing_field("properties"))?,
        })
    }
}
