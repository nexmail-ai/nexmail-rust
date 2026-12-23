pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ClickTrackingDomainResponse {
    pub data: ClickTrackingDomainResult,
}

impl ClickTrackingDomainResponse {
    pub fn builder() -> ClickTrackingDomainResponseBuilder {
        <ClickTrackingDomainResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClickTrackingDomainResponseBuilder {
    data: Option<ClickTrackingDomainResult>,
}

impl ClickTrackingDomainResponseBuilder {
    pub fn data(mut self, value: ClickTrackingDomainResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ClickTrackingDomainResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ClickTrackingDomainResponseBuilder::data)
    pub fn build(self) -> Result<ClickTrackingDomainResponse, BuildError> {
        Ok(ClickTrackingDomainResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
