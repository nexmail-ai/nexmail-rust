pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ClickTrackingProgress {
    /// The CNAME points at the tracking target
    #[serde(default)]
    pub dns: bool,
    /// The certificate is issued and live
    #[serde(default)]
    pub certificate: bool,
    /// The HTTPS check passed and links use the domain
    #[serde(default)]
    pub https: bool,
}

impl ClickTrackingProgress {
    pub fn builder() -> ClickTrackingProgressBuilder {
        <ClickTrackingProgressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClickTrackingProgressBuilder {
    dns: Option<bool>,
    certificate: Option<bool>,
    https: Option<bool>,
}

impl ClickTrackingProgressBuilder {
    pub fn dns(mut self, value: bool) -> Self {
        self.dns = Some(value);
        self
    }

    pub fn certificate(mut self, value: bool) -> Self {
        self.certificate = Some(value);
        self
    }

    pub fn https(mut self, value: bool) -> Self {
        self.https = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ClickTrackingProgress`].
    /// This method will fail if any of the following fields are not set:
    /// - [`dns`](ClickTrackingProgressBuilder::dns)
    /// - [`certificate`](ClickTrackingProgressBuilder::certificate)
    /// - [`https`](ClickTrackingProgressBuilder::https)
    pub fn build(self) -> Result<ClickTrackingProgress, BuildError> {
        Ok(ClickTrackingProgress {
            dns: self.dns.ok_or_else(|| BuildError::missing_field("dns"))?,
            certificate: self
                .certificate
                .ok_or_else(|| BuildError::missing_field("certificate"))?,
            https: self
                .https
                .ok_or_else(|| BuildError::missing_field("https"))?,
        })
    }
}
