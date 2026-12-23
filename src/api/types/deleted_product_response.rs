pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeletedProductResponse {
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub id: String,
}

impl DeletedProductResponse {
    pub fn builder() -> DeletedProductResponseBuilder {
        <DeletedProductResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeletedProductResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeletedProductResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeletedProductResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeletedProductResponseBuilder::deleted)
    /// - [`id`](DeletedProductResponseBuilder::id)
    pub fn build(self) -> Result<DeletedProductResponse, BuildError> {
        Ok(DeletedProductResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
