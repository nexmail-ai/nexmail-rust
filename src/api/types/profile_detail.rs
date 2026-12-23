pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProfileDetail {
    #[serde(rename = "profileId")]
    #[serde(default)]
    pub profile_id: String,
    /// Lowercased
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Your id for this person, when set
    #[serde(rename = "externalId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Where the profile came from: 'nexmail', 'klaviyo', or the store's domain
    #[serde(default)]
    pub source: String,
    /// Custom properties
    #[serde(default)]
    pub properties: HashMap<String, serde_json::Value>,
    /// Null when the profile has never had email consent recorded
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consent: Option<ProfileConsentState>,
    /// Set when the address cannot be mailed by this brand
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppression: Option<ProfileSuppression>,
    /// Memberships of the brand's lists
    #[serde(default)]
    pub lists: Vec<ProfileListMembership>,
    #[serde(rename = "createdAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "updatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub updated_at: Option<DateTime<FixedOffset>>,
}

impl ProfileDetail {
    pub fn builder() -> ProfileDetailBuilder {
        <ProfileDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileDetailBuilder {
    profile_id: Option<String>,
    email: Option<String>,
    external_id: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    phone: Option<String>,
    source: Option<String>,
    properties: Option<HashMap<String, serde_json::Value>>,
    consent: Option<ProfileConsentState>,
    suppression: Option<ProfileSuppression>,
    lists: Option<Vec<ProfileListMembership>>,
    created_at: Option<DateTime<FixedOffset>>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl ProfileDetailBuilder {
    pub fn profile_id(mut self, value: impl Into<String>) -> Self {
        self.profile_id = Some(value.into());
        self
    }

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

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    pub fn properties(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.properties = Some(value);
        self
    }

    pub fn consent(mut self, value: ProfileConsentState) -> Self {
        self.consent = Some(value);
        self
    }

    pub fn suppression(mut self, value: ProfileSuppression) -> Self {
        self.suppression = Some(value);
        self
    }

    pub fn lists(mut self, value: Vec<ProfileListMembership>) -> Self {
        self.lists = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`profile_id`](ProfileDetailBuilder::profile_id)
    /// - [`source`](ProfileDetailBuilder::source)
    /// - [`properties`](ProfileDetailBuilder::properties)
    /// - [`lists`](ProfileDetailBuilder::lists)
    pub fn build(self) -> Result<ProfileDetail, BuildError> {
        Ok(ProfileDetail {
            profile_id: self
                .profile_id
                .ok_or_else(|| BuildError::missing_field("profile_id"))?,
            email: self.email,
            external_id: self.external_id,
            first_name: self.first_name,
            last_name: self.last_name,
            phone: self.phone,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            properties: self
                .properties
                .ok_or_else(|| BuildError::missing_field("properties"))?,
            consent: self.consent,
            suppression: self.suppression,
            lists: self
                .lists
                .ok_or_else(|| BuildError::missing_field("lists"))?,
            created_at: self.created_at,
            updated_at: self.updated_at,
        })
    }
}
