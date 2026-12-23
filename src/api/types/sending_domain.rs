pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SendingDomain {
    /// The domain mail is sent from, e.g. mail.yourbrand.com
    #[serde(default)]
    pub domain: String,
    /// The From address, always at the domain
    #[serde(rename = "fromAddress")]
    #[serde(default)]
    pub from_address: String,
    /// The From display name
    #[serde(rename = "fromName")]
    #[serde(default)]
    pub from_name: String,
    #[serde(rename = "replyTo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    /// Custom MAIL FROM domain, send.<domain>
    #[serde(rename = "mailFromDomain")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mail_from_domain: Option<String>,
    /// pending: waiting for the DNS records. verified: ready to send. failed: not found within 72 hours; verify again to restart
    #[serde(default)]
    pub status: SendingDomainStatus,
    /// Whether the brand may send right now; auto_paused when bounce or complaint rates crossed the line
    #[serde(rename = "sendingState")]
    #[serde(default)]
    pub sending_state: SendingDomainSendingState,
    #[serde(rename = "pausedReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused_reason: Option<String>,
    /// The records to add at the DNS provider, each with its status
    #[serde(default)]
    pub records: Vec<SendingDnsRecord>,
    pub dmarc: SendingDmarc,
    /// ISO time of the last check
    #[serde(rename = "lastCheckedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_checked_at: Option<String>,
    /// What is still missing, or why verification failed
    #[serde(rename = "lastError")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

impl SendingDomain {
    pub fn builder() -> SendingDomainBuilder {
        <SendingDomainBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendingDomainBuilder {
    domain: Option<String>,
    from_address: Option<String>,
    from_name: Option<String>,
    reply_to: Option<String>,
    mail_from_domain: Option<String>,
    status: Option<SendingDomainStatus>,
    sending_state: Option<SendingDomainSendingState>,
    paused_reason: Option<String>,
    records: Option<Vec<SendingDnsRecord>>,
    dmarc: Option<SendingDmarc>,
    last_checked_at: Option<String>,
    last_error: Option<String>,
}

impl SendingDomainBuilder {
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

    pub fn mail_from_domain(mut self, value: impl Into<String>) -> Self {
        self.mail_from_domain = Some(value.into());
        self
    }

    pub fn status(mut self, value: SendingDomainStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn sending_state(mut self, value: SendingDomainSendingState) -> Self {
        self.sending_state = Some(value);
        self
    }

    pub fn paused_reason(mut self, value: impl Into<String>) -> Self {
        self.paused_reason = Some(value.into());
        self
    }

    pub fn records(mut self, value: Vec<SendingDnsRecord>) -> Self {
        self.records = Some(value);
        self
    }

    pub fn dmarc(mut self, value: SendingDmarc) -> Self {
        self.dmarc = Some(value);
        self
    }

    pub fn last_checked_at(mut self, value: impl Into<String>) -> Self {
        self.last_checked_at = Some(value.into());
        self
    }

    pub fn last_error(mut self, value: impl Into<String>) -> Self {
        self.last_error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SendingDomain`].
    /// This method will fail if any of the following fields are not set:
    /// - [`domain`](SendingDomainBuilder::domain)
    /// - [`from_address`](SendingDomainBuilder::from_address)
    /// - [`from_name`](SendingDomainBuilder::from_name)
    /// - [`status`](SendingDomainBuilder::status)
    /// - [`sending_state`](SendingDomainBuilder::sending_state)
    /// - [`records`](SendingDomainBuilder::records)
    /// - [`dmarc`](SendingDomainBuilder::dmarc)
    pub fn build(self) -> Result<SendingDomain, BuildError> {
        Ok(SendingDomain {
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
            mail_from_domain: self.mail_from_domain,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            sending_state: self
                .sending_state
                .ok_or_else(|| BuildError::missing_field("sending_state"))?,
            paused_reason: self.paused_reason,
            records: self
                .records
                .ok_or_else(|| BuildError::missing_field("records"))?,
            dmarc: self
                .dmarc
                .ok_or_else(|| BuildError::missing_field("dmarc"))?,
            last_checked_at: self.last_checked_at,
            last_error: self.last_error,
        })
    }
}
