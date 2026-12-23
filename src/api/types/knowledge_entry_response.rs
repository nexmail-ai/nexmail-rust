pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct KnowledgeEntryResponse {
    pub data: KnowledgeEntry,
}

impl KnowledgeEntryResponse {
    pub fn builder() -> KnowledgeEntryResponseBuilder {
        <KnowledgeEntryResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct KnowledgeEntryResponseBuilder {
    data: Option<KnowledgeEntry>,
}

impl KnowledgeEntryResponseBuilder {
    pub fn data(mut self, value: KnowledgeEntry) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`KnowledgeEntryResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](KnowledgeEntryResponseBuilder::data)
    pub fn build(self) -> Result<KnowledgeEntryResponse, BuildError> {
        Ok(KnowledgeEntryResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
