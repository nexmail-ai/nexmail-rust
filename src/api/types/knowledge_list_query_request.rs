pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct KnowledgeListQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListKnowledgeRequestStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<ListKnowledgeRequestType>,
    /// Matches the statement text
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// Max 200, default 50
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl KnowledgeListQueryRequest {
    pub fn builder() -> KnowledgeListQueryRequestBuilder {
        <KnowledgeListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct KnowledgeListQueryRequestBuilder {
    status: Option<ListKnowledgeRequestStatus>,
    r#type: Option<ListKnowledgeRequestType>,
    search: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

impl KnowledgeListQueryRequestBuilder {
    pub fn status(mut self, value: ListKnowledgeRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn r#type(mut self, value: ListKnowledgeRequestType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`KnowledgeListQueryRequest`].
    pub fn build(self) -> Result<KnowledgeListQueryRequest, BuildError> {
        Ok(KnowledgeListQueryRequest {
            status: self.status,
            r#type: self.r#type,
            search: self.search,
            limit: self.limit,
            offset: self.offset,
        })
    }
}
