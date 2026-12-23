pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetupClickTrackingDomain {
    /// Subdomain label under the sending domain (default "click"); a full host under the sending domain is accepted too. "send" is taken by the bounce records
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subdomain: Option<String>,
}

impl SetupClickTrackingDomain {
    pub fn builder() -> SetupClickTrackingDomainBuilder {
        <SetupClickTrackingDomainBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetupClickTrackingDomainBuilder {
    subdomain: Option<String>,
}

impl SetupClickTrackingDomainBuilder {
    pub fn subdomain(mut self, value: impl Into<String>) -> Self {
        self.subdomain = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SetupClickTrackingDomain`].
    pub fn build(self) -> Result<SetupClickTrackingDomain, BuildError> {
        Ok(SetupClickTrackingDomain {
            subdomain: self.subdomain,
        })
    }
}
