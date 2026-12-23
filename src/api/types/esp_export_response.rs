pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EspExportResponse {
    #[serde(default)]
    pub data: EspExportResult,
}

impl EspExportResponse {
    pub fn builder() -> EspExportResponseBuilder {
        <EspExportResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspExportResponseBuilder {
    data: Option<EspExportResult>,
}

impl EspExportResponseBuilder {
    pub fn data(mut self, value: EspExportResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspExportResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](EspExportResponseBuilder::data)
    pub fn build(self) -> Result<EspExportResponse, BuildError> {
        Ok(EspExportResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
