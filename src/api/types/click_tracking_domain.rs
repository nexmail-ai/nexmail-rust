pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ClickTrackingDomain {
    /// The tracking host, e.g. click.mail.brand.com
    #[serde(default)]
    pub hostname: String,
    /// The sending domain the host sits under
    #[serde(rename = "sendingDomain")]
    #[serde(default)]
    pub sending_domain: String,
    /// pending_dns: waiting for the CNAME. pending_cert: the certificate is issuing. verifying: waiting for the HTTPS check. active: links and opens use it. failed: gave up, or switched back to the default tracking domain. removing: being switched back. removed: no longer used
    #[serde(default)]
    pub status: ClickTrackingDomainStatus,
    /// The one record to add, and keep in place while the domain is in use
    pub record: ClickTrackingRecord,
    #[serde(default)]
    pub progress: ClickTrackingProgress,
    /// What the last check found wrong: dns_proxied (the record is proxied; set it to DNS only), caa_blocks_amazon (CAA records must allow amazon.com to issue), dns_wrong_target, https_check_failed, and so on
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<ClickTrackingDomainProblem>,
    /// The last error or what is still missing
    #[serde(rename = "lastError")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    #[serde(rename = "lastCheckedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_checked_at: Option<String>,
    #[serde(rename = "activatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activated_at: Option<String>,
    #[serde(rename = "failedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_at: Option<String>,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    pub created_at: String,
}

impl ClickTrackingDomain {
    pub fn builder() -> ClickTrackingDomainBuilder {
        <ClickTrackingDomainBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClickTrackingDomainBuilder {
    hostname: Option<String>,
    sending_domain: Option<String>,
    status: Option<ClickTrackingDomainStatus>,
    record: Option<ClickTrackingRecord>,
    progress: Option<ClickTrackingProgress>,
    problem: Option<ClickTrackingDomainProblem>,
    last_error: Option<String>,
    last_checked_at: Option<String>,
    activated_at: Option<String>,
    failed_at: Option<String>,
    created_at: Option<String>,
}

impl ClickTrackingDomainBuilder {
    pub fn hostname(mut self, value: impl Into<String>) -> Self {
        self.hostname = Some(value.into());
        self
    }

    pub fn sending_domain(mut self, value: impl Into<String>) -> Self {
        self.sending_domain = Some(value.into());
        self
    }

    pub fn status(mut self, value: ClickTrackingDomainStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn record(mut self, value: ClickTrackingRecord) -> Self {
        self.record = Some(value);
        self
    }

    pub fn progress(mut self, value: ClickTrackingProgress) -> Self {
        self.progress = Some(value);
        self
    }

    pub fn problem(mut self, value: ClickTrackingDomainProblem) -> Self {
        self.problem = Some(value);
        self
    }

    pub fn last_error(mut self, value: impl Into<String>) -> Self {
        self.last_error = Some(value.into());
        self
    }

    pub fn last_checked_at(mut self, value: impl Into<String>) -> Self {
        self.last_checked_at = Some(value.into());
        self
    }

    pub fn activated_at(mut self, value: impl Into<String>) -> Self {
        self.activated_at = Some(value.into());
        self
    }

    pub fn failed_at(mut self, value: impl Into<String>) -> Self {
        self.failed_at = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ClickTrackingDomain`].
    /// This method will fail if any of the following fields are not set:
    /// - [`hostname`](ClickTrackingDomainBuilder::hostname)
    /// - [`sending_domain`](ClickTrackingDomainBuilder::sending_domain)
    /// - [`status`](ClickTrackingDomainBuilder::status)
    /// - [`record`](ClickTrackingDomainBuilder::record)
    /// - [`progress`](ClickTrackingDomainBuilder::progress)
    /// - [`created_at`](ClickTrackingDomainBuilder::created_at)
    pub fn build(self) -> Result<ClickTrackingDomain, BuildError> {
        Ok(ClickTrackingDomain {
            hostname: self
                .hostname
                .ok_or_else(|| BuildError::missing_field("hostname"))?,
            sending_domain: self
                .sending_domain
                .ok_or_else(|| BuildError::missing_field("sending_domain"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            record: self
                .record
                .ok_or_else(|| BuildError::missing_field("record"))?,
            progress: self
                .progress
                .ok_or_else(|| BuildError::missing_field("progress"))?,
            problem: self.problem,
            last_error: self.last_error,
            last_checked_at: self.last_checked_at,
            activated_at: self.activated_at,
            failed_at: self.failed_at,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
        })
    }
}
