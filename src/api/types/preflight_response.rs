pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PreflightResponse {
    pub data: PreflightResult,
}

impl PreflightResponse {
    pub fn builder() -> PreflightResponseBuilder {
        <PreflightResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PreflightResponseBuilder {
    data: Option<PreflightResult>,
}

impl PreflightResponseBuilder {
    pub fn data(mut self, value: PreflightResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PreflightResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PreflightResponseBuilder::data)
    pub fn build(self) -> Result<PreflightResponse, BuildError> {
        Ok(PreflightResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
