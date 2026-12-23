pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BrandExtraction {
    #[serde(default)]
    pub status: BrandExtractionStatus,
    #[serde(rename = "extractedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extracted_at: Option<DateTime<FixedOffset>>,
    /// URL the data was extracted from
    #[serde(rename = "sourceUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
}

impl BrandExtraction {
    pub fn builder() -> BrandExtractionBuilder {
        <BrandExtractionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandExtractionBuilder {
    status: Option<BrandExtractionStatus>,
    extracted_at: Option<DateTime<FixedOffset>>,
    source_url: Option<String>,
}

impl BrandExtractionBuilder {
    pub fn status(mut self, value: BrandExtractionStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn extracted_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.extracted_at = Some(value);
        self
    }

    pub fn source_url(mut self, value: impl Into<String>) -> Self {
        self.source_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BrandExtraction`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](BrandExtractionBuilder::status)
    pub fn build(self) -> Result<BrandExtraction, BuildError> {
        Ok(BrandExtraction {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            extracted_at: self.extracted_at,
            source_url: self.source_url,
        })
    }
}
