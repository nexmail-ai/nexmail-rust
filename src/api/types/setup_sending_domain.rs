pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetupSendingDomain {
    /// A domain or subdomain the brand controls, e.g. mail.yourbrand.com. A subdomain keeps the root domain's mail untouched
    #[serde(default)]
    pub domain: String,
    /// The From address; must end in @<domain>
    #[serde(rename = "fromAddress")]
    #[serde(default)]
    pub from_address: String,
    /// The From display name
    #[serde(rename = "fromName")]
    #[serde(default)]
    pub from_name: String,
    /// Reply-To, any domain
    #[serde(rename = "replyTo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
}

impl SetupSendingDomain {
    pub fn builder() -> SetupSendingDomainBuilder {
        <SetupSendingDomainBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetupSendingDomainBuilder {
    domain: Option<String>,
    from_address: Option<String>,
    from_name: Option<String>,
    reply_to: Option<String>,
}

impl SetupSendingDomainBuilder {
    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn from_address(mut self, value: impl Into<String>) -> Self {
        self.from_address = Some(value.into());
        self
    }

    pub fn from_name(mut self, value: impl Into<String>) -> Self {
        self.from_name = Some(value.into());
        self
    }

    pub fn reply_to(mut self, value: impl Into<String>) -> Self {
        self.reply_to = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SetupSendingDomain`].
    /// This method will fail if any of the following fields are not set:
    /// - [`domain`](SetupSendingDomainBuilder::domain)
    /// - [`from_address`](SetupSendingDomainBuilder::from_address)
    /// - [`from_name`](SetupSendingDomainBuilder::from_name)
    pub fn build(self) -> Result<SetupSendingDomain, BuildError> {
        Ok(SetupSendingDomain {
            domain: self
                .domain
                .ok_or_else(|| BuildError::missing_field("domain"))?,
            from_address: self
                .from_address
                .ok_or_else(|| BuildError::missing_field("from_address"))?,
            from_name: self
                .from_name
                .ok_or_else(|| BuildError::missing_field("from_name"))?,
            reply_to: self.reply_to,
        })
    }
}
