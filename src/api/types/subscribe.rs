pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Subscribe {
    #[serde(default)]
    pub email: String,
    /// Your id for this person
    #[serde(rename = "externalId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Proof of the consent this subscribe rests on. Required: every subscribe is recorded.
    #[serde(default)]
    pub consent: Consent,
}

impl Subscribe {
    pub fn builder() -> SubscribeBuilder {
        <SubscribeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscribeBuilder {
    email: Option<String>,
    external_id: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    consent: Option<Consent>,
}

impl SubscribeBuilder {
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

    pub fn consent(mut self, value: Consent) -> Self {
        self.consent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Subscribe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](SubscribeBuilder::email)
    /// - [`consent`](SubscribeBuilder::consent)
    pub fn build(self) -> Result<Subscribe, BuildError> {
        Ok(Subscribe {
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            external_id: self.external_id,
            first_name: self.first_name,
            last_name: self.last_name,
            consent: self
                .consent
                .ok_or_else(|| BuildError::missing_field("consent"))?,
        })
    }
}
