pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SendingDmarc {
    /// found: _dmarc.<domain> has a DMARC record. inherited: it has none, and the organizational domain's record covers it. missing: neither has one (optional; add the recommended record). not_checked: no lookup yet
    #[serde(default)]
    pub status: SendingDmarcStatus,
    /// The organizational domain looked up after the domain itself
    #[serde(rename = "parentDomain")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_domain: Option<String>,
    /// ISO time of the last DMARC lookup
    #[serde(rename = "checkedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<String>,
}

impl SendingDmarc {
    pub fn builder() -> SendingDmarcBuilder {
        <SendingDmarcBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendingDmarcBuilder {
    status: Option<SendingDmarcStatus>,
    parent_domain: Option<String>,
    checked_at: Option<String>,
}

impl SendingDmarcBuilder {
    pub fn status(mut self, value: SendingDmarcStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn parent_domain(mut self, value: impl Into<String>) -> Self {
        self.parent_domain = Some(value.into());
        self
    }

    pub fn checked_at(mut self, value: impl Into<String>) -> Self {
        self.checked_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SendingDmarc`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](SendingDmarcBuilder::status)
    pub fn build(self) -> Result<SendingDmarc, BuildError> {
        Ok(SendingDmarc {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            parent_domain: self.parent_domain,
            checked_at: self.checked_at,
        })
    }
}
