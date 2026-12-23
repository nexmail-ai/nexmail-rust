pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TemplateList {
    #[serde(default)]
    pub data: Vec<TemplateSummary>,
    /// Total matching records, not the size of this page
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total: f64,
    /// True when more records exist past this page
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
}

impl TemplateList {
    pub fn builder() -> TemplateListBuilder {
        <TemplateListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TemplateListBuilder {
    data: Option<Vec<TemplateSummary>>,
    total: Option<f64>,
    has_more: Option<bool>,
}

impl TemplateListBuilder {
    pub fn data(mut self, value: Vec<TemplateSummary>) -> Self {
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

    /// Consumes the builder and constructs a [`TemplateList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](TemplateListBuilder::data)
    /// - [`total`](TemplateListBuilder::total)
    /// - [`has_more`](TemplateListBuilder::has_more)
    pub fn build(self) -> Result<TemplateList, BuildError> {
        Ok(TemplateList {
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
