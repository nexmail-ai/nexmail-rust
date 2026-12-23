pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeletedWebhookResponse {
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub id: String,
}

impl DeletedWebhookResponse {
    pub fn builder() -> DeletedWebhookResponseBuilder {
        <DeletedWebhookResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeletedWebhookResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeletedWebhookResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeletedWebhookResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeletedWebhookResponseBuilder::deleted)
    /// - [`id`](DeletedWebhookResponseBuilder::id)
    pub fn build(self) -> Result<DeletedWebhookResponse, BuildError> {
        Ok(DeletedWebhookResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
