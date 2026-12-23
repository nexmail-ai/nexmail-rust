pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BrandSummary {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    #[serde(rename = "extractionStatus")]
    #[serde(default)]
    pub extraction_status: BrandSummaryExtractionStatus,
}

impl BrandSummary {
    pub fn builder() -> BrandSummaryBuilder {
        <BrandSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandSummaryBuilder {
    id: Option<String>,
    name: Option<String>,
    website: Option<String>,
    extraction_status: Option<BrandSummaryExtractionStatus>,
}

impl BrandSummaryBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }

    pub fn extraction_status(mut self, value: BrandSummaryExtractionStatus) -> Self {
        self.extraction_status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BrandSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BrandSummaryBuilder::id)
    /// - [`name`](BrandSummaryBuilder::name)
    /// - [`extraction_status`](BrandSummaryBuilder::extraction_status)
    pub fn build(self) -> Result<BrandSummary, BuildError> {
        Ok(BrandSummary {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            website: self.website,
            extraction_status: self
                .extraction_status
                .ok_or_else(|| BuildError::missing_field("extraction_status"))?,
        })
    }
}
