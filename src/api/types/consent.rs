pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Consent {
    /// Where consent was given, e.g. a form or checkout name. Stored on the consent record.
    #[serde(default)]
    pub source: String,
    /// The consent wording the person agreed to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The person's IP address
    #[serde(rename = "ipAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// The person's user agent
    #[serde(rename = "userAgent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
}

impl Consent {
    pub fn builder() -> ConsentBuilder {
        <ConsentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConsentBuilder {
    source: Option<String>,
    text: Option<String>,
    ip_address: Option<String>,
    user_agent: Option<String>,
}

impl ConsentBuilder {
    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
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

    /// Consumes the builder and constructs a [`Consent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`source`](ConsentBuilder::source)
    pub fn build(self) -> Result<Consent, BuildError> {
        Ok(Consent {
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            text: self.text,
            ip_address: self.ip_address,
            user_agent: self.user_agent,
        })
    }
}
