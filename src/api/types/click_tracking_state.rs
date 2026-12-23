pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ClickTrackingState {
    /// False where custom click tracking domains are not offered: nothing can be set up, and the writes answer 503
    #[serde(default)]
    pub available: bool,
    /// What the CNAME points at
    #[serde(rename = "cnameTarget")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cname_target: Option<String>,
    /// The brand's sending domain, if any
    #[serde(rename = "sendingDomain")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sending_domain: Option<String>,
    /// Setup needs a verified sending domain
    #[serde(rename = "sendingDomainVerified")]
    #[serde(default)]
    pub sending_domain_verified: bool,
    /// click.<sending domain>
    #[serde(rename = "suggestedHostname")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_hostname: Option<String>,
    /// The host links and opens use right now; null means the default tracking domain
    #[serde(rename = "trackingDomainInUse")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_domain_in_use: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<ClickTrackingDomain>,
}

impl ClickTrackingState {
    pub fn builder() -> ClickTrackingStateBuilder {
        <ClickTrackingStateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClickTrackingStateBuilder {
    available: Option<bool>,
    cname_target: Option<String>,
    sending_domain: Option<String>,
    sending_domain_verified: Option<bool>,
    suggested_hostname: Option<String>,
    tracking_domain_in_use: Option<String>,
    domain: Option<ClickTrackingDomain>,
}

impl ClickTrackingStateBuilder {
    pub fn available(mut self, value: bool) -> Self {
        self.available = Some(value);
        self
    }

    pub fn cname_target(mut self, value: impl Into<String>) -> Self {
        self.cname_target = Some(value.into());
        self
    }

    pub fn sending_domain(mut self, value: impl Into<String>) -> Self {
        self.sending_domain = Some(value.into());
        self
    }

    pub fn sending_domain_verified(mut self, value: bool) -> Self {
        self.sending_domain_verified = Some(value);
        self
    }

    pub fn suggested_hostname(mut self, value: impl Into<String>) -> Self {
        self.suggested_hostname = Some(value.into());
        self
    }

    pub fn tracking_domain_in_use(mut self, value: impl Into<String>) -> Self {
        self.tracking_domain_in_use = Some(value.into());
        self
    }

    pub fn domain(mut self, value: ClickTrackingDomain) -> Self {
        self.domain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ClickTrackingState`].
    /// This method will fail if any of the following fields are not set:
    /// - [`available`](ClickTrackingStateBuilder::available)
    /// - [`sending_domain_verified`](ClickTrackingStateBuilder::sending_domain_verified)
    pub fn build(self) -> Result<ClickTrackingState, BuildError> {
        Ok(ClickTrackingState {
            available: self
                .available
                .ok_or_else(|| BuildError::missing_field("available"))?,
            cname_target: self.cname_target,
            sending_domain: self.sending_domain,
            sending_domain_verified: self
                .sending_domain_verified
                .ok_or_else(|| BuildError::missing_field("sending_domain_verified"))?,
            suggested_hostname: self.suggested_hostname,
            tracking_domain_in_use: self.tracking_domain_in_use,
            domain: self.domain,
        })
    }
}
