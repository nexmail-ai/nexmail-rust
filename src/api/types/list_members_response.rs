pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListMembersResponse {
    #[serde(default)]
    pub data: ListMembers,
}

impl ListMembersResponse {
    pub fn builder() -> ListMembersResponseBuilder {
        <ListMembersResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMembersResponseBuilder {
    data: Option<ListMembers>,
}

impl ListMembersResponseBuilder {
    pub fn data(mut self, value: ListMembers) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListMembersResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListMembersResponseBuilder::data)
    pub fn build(self) -> Result<ListMembersResponse, BuildError> {
        Ok(ListMembersResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
