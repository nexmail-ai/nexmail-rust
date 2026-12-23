pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BulkSubscribeProfile {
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
    /// Custom properties, as on POST /profiles. Reserved keys are ignored and listed in ignoredKeys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<HashMap<String, serde_json::Value>>,
    /// This person's own consent proof; when omitted the call's consent applies
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consent: Option<Consent>,
}

impl BulkSubscribeProfile {
    pub fn builder() -> BulkSubscribeProfileBuilder {
        <BulkSubscribeProfileBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkSubscribeProfileBuilder {
    email: Option<String>,
    external_id: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    properties: Option<HashMap<String, serde_json::Value>>,
    consent: Option<Consent>,
}

impl BulkSubscribeProfileBuilder {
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

    pub fn consent(mut self, value: Consent) -> Self {
        self.consent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkSubscribeProfile`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](BulkSubscribeProfileBuilder::email)
    pub fn build(self) -> Result<BulkSubscribeProfile, BuildError> {
        Ok(BulkSubscribeProfile {
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            external_id: self.external_id,
            first_name: self.first_name,
            last_name: self.last_name,
            properties: self.properties,
            consent: self.consent,
        })
    }
}
