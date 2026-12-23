pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateListResult {
    #[serde(default)]
    pub list: SubscriberList,
    /// False when a live list of that name already existed; its settings were left as they are
    #[serde(default)]
    pub created: bool,
}

impl CreateListResult {
    pub fn builder() -> CreateListResultBuilder {
        <CreateListResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateListResultBuilder {
    list: Option<SubscriberList>,
    created: Option<bool>,
}

impl CreateListResultBuilder {
    pub fn list(mut self, value: SubscriberList) -> Self {
        self.list = Some(value);
        self
    }

    pub fn created(mut self, value: bool) -> Self {
        self.created = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateListResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`list`](CreateListResultBuilder::list)
    /// - [`created`](CreateListResultBuilder::created)
    pub fn build(self) -> Result<CreateListResult, BuildError> {
        Ok(CreateListResult {
            list: self.list.ok_or_else(|| BuildError::missing_field("list"))?,
            created: self
                .created
                .ok_or_else(|| BuildError::missing_field("created"))?,
        })
    }
}
