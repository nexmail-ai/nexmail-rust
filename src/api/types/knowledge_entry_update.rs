pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct KnowledgeEntryUpdate {
    /// What kind of statement this is: fact, rule, preference, claim, audience, value_prop, or dont (something the brand never says or does).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<KnowledgeEntryUpdateType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement: Option<String>,
    /// Replaces the tag list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Replaces the channel list. Channels the entry applies to. ['*'] (the default) means every channel; otherwise e.g. ['email'].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<Vec<String>>,
}

impl KnowledgeEntryUpdate {
    pub fn builder() -> KnowledgeEntryUpdateBuilder {
        <KnowledgeEntryUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct KnowledgeEntryUpdateBuilder {
    r#type: Option<KnowledgeEntryUpdateType>,
    statement: Option<String>,
    tags: Option<Vec<String>>,
    channels: Option<Vec<String>>,
}

impl KnowledgeEntryUpdateBuilder {
    pub fn r#type(mut self, value: KnowledgeEntryUpdateType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn statement(mut self, value: impl Into<String>) -> Self {
        self.statement = Some(value.into());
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

    /// Consumes the builder and constructs a [`KnowledgeEntryUpdate`].
    pub fn build(self) -> Result<KnowledgeEntryUpdate, BuildError> {
        Ok(KnowledgeEntryUpdate {
            r#type: self.r#type,
            statement: self.statement,
            tags: self.tags,
            channels: self.channels,
        })
    }
}
