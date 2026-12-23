pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct KnowledgeEntry {
    #[serde(default)]
    pub id: String,
    /// What kind of statement this is: fact, rule, preference, claim, audience, value_prop, or dont (something the brand never says or does).
    pub r#type: KnowledgeEntryType,
    #[serde(default)]
    pub statement: String,
    /// active entries are used when designing. proposed entries were learned by nexmail and wait for review in the app; rejected, stale and superseded entries are not used.
    #[serde(default)]
    pub status: KnowledgeEntryStatus,
    /// Where the entry came from, e.g. manual, document, feedback.
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Channels the entry applies to. ['*'] (the default) means every channel; otherwise e.g. ['email'].
    #[serde(default)]
    pub channels: Vec<String>,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    pub updated_at: String,
}

impl KnowledgeEntry {
    pub fn builder() -> KnowledgeEntryBuilder {
        <KnowledgeEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct KnowledgeEntryBuilder {
    id: Option<String>,
    r#type: Option<KnowledgeEntryType>,
    statement: Option<String>,
    status: Option<KnowledgeEntryStatus>,
    source: Option<String>,
    tags: Option<Vec<String>>,
    channels: Option<Vec<String>>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

impl KnowledgeEntryBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: KnowledgeEntryType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn statement(mut self, value: impl Into<String>) -> Self {
        self.statement = Some(value.into());
        self
    }

    pub fn status(mut self, value: KnowledgeEntryStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn channels(mut self, value: Vec<String>) -> Self {
        self.channels = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`KnowledgeEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](KnowledgeEntryBuilder::id)
    /// - [`r#type`](KnowledgeEntryBuilder::r#type)
    /// - [`statement`](KnowledgeEntryBuilder::statement)
    /// - [`status`](KnowledgeEntryBuilder::status)
    /// - [`source`](KnowledgeEntryBuilder::source)
    /// - [`tags`](KnowledgeEntryBuilder::tags)
    /// - [`channels`](KnowledgeEntryBuilder::channels)
    /// - [`created_at`](KnowledgeEntryBuilder::created_at)
    /// - [`updated_at`](KnowledgeEntryBuilder::updated_at)
    pub fn build(self) -> Result<KnowledgeEntry, BuildError> {
        Ok(KnowledgeEntry {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            statement: self
                .statement
                .ok_or_else(|| BuildError::missing_field("statement"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            tags: self.tags.ok_or_else(|| BuildError::missing_field("tags"))?,
            channels: self
                .channels
                .ok_or_else(|| BuildError::missing_field("channels"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
