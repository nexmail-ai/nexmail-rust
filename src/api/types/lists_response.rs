pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListsResponse {
    #[serde(default)]
    pub data: Lists,
}

impl ListsResponse {
    pub fn builder() -> ListsResponseBuilder {
        <ListsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListsResponseBuilder {
    data: Option<Lists>,
}

impl ListsResponseBuilder {
    pub fn data(mut self, value: Lists) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListsResponseBuilder::data)
    pub fn build(self) -> Result<ListsResponse, BuildError> {
        Ok(ListsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
