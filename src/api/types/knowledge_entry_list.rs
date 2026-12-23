pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct KnowledgeEntryList {
    #[serde(default)]
    pub data: Vec<KnowledgeEntry>,
    /// Total matching records, not the size of this page
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total: f64,
    /// True when more records exist past this page.
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
}

impl KnowledgeEntryList {
    pub fn builder() -> KnowledgeEntryListBuilder {
        <KnowledgeEntryListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct KnowledgeEntryListBuilder {
    data: Option<Vec<KnowledgeEntry>>,
    total: Option<f64>,
    has_more: Option<bool>,
}

impl KnowledgeEntryListBuilder {
    pub fn data(mut self, value: Vec<KnowledgeEntry>) -> Self {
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

    /// Consumes the builder and constructs a [`KnowledgeEntryList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](KnowledgeEntryListBuilder::data)
    /// - [`total`](KnowledgeEntryListBuilder::total)
    /// - [`has_more`](KnowledgeEntryListBuilder::has_more)
    pub fn build(self) -> Result<KnowledgeEntryList, BuildError> {
        Ok(KnowledgeEntryList {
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
