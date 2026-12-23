pub use crate::prelude::*;

/// Query parameters for members
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MembersQueryRequest {
    /// Only members in this status; default all
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<MemberStatus>,
    /// nextCursor from the previous page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl MembersQueryRequest {
    pub fn builder() -> MembersQueryRequestBuilder {
        <MembersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MembersQueryRequestBuilder {
    status: Option<MemberStatus>,
    cursor: Option<String>,
    limit: Option<i64>,
}

impl MembersQueryRequestBuilder {
    pub fn status(mut self, value: MemberStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MembersQueryRequest`].
    pub fn build(self) -> Result<MembersQueryRequest, BuildError> {
        Ok(MembersQueryRequest {
            status: self.status,
            cursor: self.cursor,
            limit: self.limit,
        })
    }
}
