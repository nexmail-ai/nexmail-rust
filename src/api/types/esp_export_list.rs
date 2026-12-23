pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EspExportList {
    #[serde(default)]
    pub data: Vec<EspExportRecord>,
    /// Number of export records returned
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total: f64,
}

impl EspExportList {
    pub fn builder() -> EspExportListBuilder {
        <EspExportListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspExportListBuilder {
    data: Option<Vec<EspExportRecord>>,
    total: Option<f64>,
}

impl EspExportListBuilder {
    pub fn data(mut self, value: Vec<EspExportRecord>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspExportList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](EspExportListBuilder::data)
    /// - [`total`](EspExportListBuilder::total)
    pub fn build(self) -> Result<EspExportList, BuildError> {
        Ok(EspExportList {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
        })
    }
}
