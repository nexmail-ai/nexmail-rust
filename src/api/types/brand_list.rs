pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BrandList {
    #[serde(default)]
    pub data: Vec<BrandSummary>,
    /// Total brands in the organization
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total: f64,
    /// True when more records exist past this page
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
}

impl BrandList {
    pub fn builder() -> BrandListBuilder {
        <BrandListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandListBuilder {
    data: Option<Vec<BrandSummary>>,
    total: Option<f64>,
    has_more: Option<bool>,
}

impl BrandListBuilder {
    pub fn data(mut self, value: Vec<BrandSummary>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BrandList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](BrandListBuilder::data)
    /// - [`total`](BrandListBuilder::total)
    /// - [`has_more`](BrandListBuilder::has_more)
    pub fn build(self) -> Result<BrandList, BuildError> {
        Ok(BrandList {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
        })
    }
}
