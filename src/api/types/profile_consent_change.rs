pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfileConsentChange {
    /// Where the request came from, stored on the consent record. Default 'api'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The person's IP address, when they asked themselves
    #[serde(rename = "ipAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// The person's user agent
    #[serde(rename = "userAgent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
}

impl ProfileConsentChange {
    pub fn builder() -> ProfileConsentChangeBuilder {
        <ProfileConsentChangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileConsentChangeBuilder {
    source: Option<String>,
    ip_address: Option<String>,
    user_agent: Option<String>,
}

impl ProfileConsentChangeBuilder {
    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    pub fn ip_address(mut self, value: impl Into<String>) -> Self {
        self.ip_address = Some(value.into());
        self
    }

    pub fn user_agent(mut self, value: impl Into<String>) -> Self {
        self.user_agent = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProfileConsentChange`].
    pub fn build(self) -> Result<ProfileConsentChange, BuildError> {
        Ok(ProfileConsentChange {
            source: self.source,
            ip_address: self.ip_address,
            user_agent: self.user_agent,
        })
    }
}
