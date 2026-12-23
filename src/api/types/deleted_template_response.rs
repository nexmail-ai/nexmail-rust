pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeletedTemplateResponse {
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub id: String,
}

impl DeletedTemplateResponse {
    pub fn builder() -> DeletedTemplateResponseBuilder {
        <DeletedTemplateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeletedTemplateResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeletedTemplateResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeletedTemplateResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeletedTemplateResponseBuilder::deleted)
    /// - [`id`](DeletedTemplateResponseBuilder::id)
    pub fn build(self) -> Result<DeletedTemplateResponse, BuildError> {
        Ok(DeletedTemplateResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
