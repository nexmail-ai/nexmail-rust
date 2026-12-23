pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UnsubscribeResult {
    #[serde(default)]
    pub status: UnsubscribeStatus,
}

impl UnsubscribeResult {
    pub fn builder() -> UnsubscribeResultBuilder {
        <UnsubscribeResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UnsubscribeResultBuilder {
    status: Option<UnsubscribeStatus>,
}

impl UnsubscribeResultBuilder {
    pub fn status(mut self, value: UnsubscribeStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UnsubscribeResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](UnsubscribeResultBuilder::status)
    pub fn build(self) -> Result<UnsubscribeResult, BuildError> {
        Ok(UnsubscribeResult {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
