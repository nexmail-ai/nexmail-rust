pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ClickTrackingDomainResult {
    pub domain: ClickTrackingDomain,
}

impl ClickTrackingDomainResult {
    pub fn builder() -> ClickTrackingDomainResultBuilder {
        <ClickTrackingDomainResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClickTrackingDomainResultBuilder {
    domain: Option<ClickTrackingDomain>,
}

impl ClickTrackingDomainResultBuilder {
    pub fn domain(mut self, value: ClickTrackingDomain) -> Self {
        self.domain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ClickTrackingDomainResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`domain`](ClickTrackingDomainResultBuilder::domain)
    pub fn build(self) -> Result<ClickTrackingDomainResult, BuildError> {
        Ok(ClickTrackingDomainResult {
            domain: self
                .domain
                .ok_or_else(|| BuildError::missing_field("domain"))?,
        })
    }
}
