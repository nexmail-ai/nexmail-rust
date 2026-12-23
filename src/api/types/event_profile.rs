pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventProfile {
    /// Required unless userId or externalId is given
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Your own ID for this person, as in PUT /users/{userId} and in your app. Wins over externalId
    #[serde(rename = "userId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// The externalId of POST /profiles
    #[serde(rename = "externalId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
}

impl EventProfile {
    pub fn builder() -> EventProfileBuilder {
        <EventProfileBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventProfileBuilder {
    email: Option<String>,
    user_id: Option<String>,
    external_id: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
}

impl EventProfileBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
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

    /// Consumes the builder and constructs a [`EventProfile`].
    pub fn build(self) -> Result<EventProfile, BuildError> {
        Ok(EventProfile {
            email: self.email,
            user_id: self.user_id,
            external_id: self.external_id,
            first_name: self.first_name,
            last_name: self.last_name,
        })
    }
}
