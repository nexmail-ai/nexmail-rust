pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeletedKnowledgeEntryResponse {
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub id: String,
}

impl DeletedKnowledgeEntryResponse {
    pub fn builder() -> DeletedKnowledgeEntryResponseBuilder {
        <DeletedKnowledgeEntryResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeletedKnowledgeEntryResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeletedKnowledgeEntryResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeletedKnowledgeEntryResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeletedKnowledgeEntryResponseBuilder::deleted)
    /// - [`id`](DeletedKnowledgeEntryResponseBuilder::id)
    pub fn build(self) -> Result<DeletedKnowledgeEntryResponse, BuildError> {
        Ok(DeletedKnowledgeEntryResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
