pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Lists {
    #[serde(default)]
    pub lists: Vec<SubscriberList>,
}

impl Lists {
    pub fn builder() -> ListsBuilder {
        <ListsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListsBuilder {
    lists: Option<Vec<SubscriberList>>,
}

impl ListsBuilder {
    pub fn lists(mut self, value: Vec<SubscriberList>) -> Self {
        self.lists = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Lists`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lists`](ListsBuilder::lists)
    pub fn build(self) -> Result<Lists, BuildError> {
        Ok(Lists {
            lists: self
                .lists
                .ok_or_else(|| BuildError::missing_field("lists"))?,
        })
    }
}
