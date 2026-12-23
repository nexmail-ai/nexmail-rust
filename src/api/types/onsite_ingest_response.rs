pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct OnsiteIngestResponse {
    #[serde(default)]
    pub data: OnsiteIngestResult,
}

impl OnsiteIngestResponse {
    pub fn builder() -> OnsiteIngestResponseBuilder {
        <OnsiteIngestResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnsiteIngestResponseBuilder {
    data: Option<OnsiteIngestResult>,
}

impl OnsiteIngestResponseBuilder {
    pub fn data(mut self, value: OnsiteIngestResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OnsiteIngestResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](OnsiteIngestResponseBuilder::data)
    pub fn build(self) -> Result<OnsiteIngestResponse, BuildError> {
        Ok(OnsiteIngestResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
