pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListMembers {
    /// Oldest first
    #[serde(default)]
    pub members: Vec<ListMember>,
    /// Pass as cursor for the next page; null on the last
    #[serde(rename = "nextCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

impl ListMembers {
    pub fn builder() -> ListMembersBuilder {
        <ListMembersBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMembersBuilder {
    members: Option<Vec<ListMember>>,
    next_cursor: Option<String>,
}

impl ListMembersBuilder {
    pub fn members(mut self, value: Vec<ListMember>) -> Self {
        self.members = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListMembers`].
    /// This method will fail if any of the following fields are not set:
    /// - [`members`](ListMembersBuilder::members)
    pub fn build(self) -> Result<ListMembers, BuildError> {
        Ok(ListMembers {
            members: self
                .members
                .ok_or_else(|| BuildError::missing_field("members"))?,
            next_cursor: self.next_cursor,
        })
    }
}
