pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct KnowledgeEntryCreate {
    /// What kind of statement this is: fact, rule, preference, claim, audience, value_prop, or dont (something the brand never says or does).
    pub r#type: KnowledgeEntryCreateType,
    #[serde(default)]
    pub statement: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Channels the entry applies to. ['*'] (the default) means every channel; otherwise e.g. ['email'].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<Vec<String>>,
}

impl KnowledgeEntryCreate {
    pub fn builder() -> KnowledgeEntryCreateBuilder {
        <KnowledgeEntryCreateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct KnowledgeEntryCreateBuilder {
    r#type: Option<KnowledgeEntryCreateType>,
    statement: Option<String>,
    tags: Option<Vec<String>>,
    channels: Option<Vec<String>>,
}

impl KnowledgeEntryCreateBuilder {
    pub fn r#type(mut self, value: KnowledgeEntryCreateType) -> Self {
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

    /// Consumes the builder and constructs a [`KnowledgeEntryCreate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](KnowledgeEntryCreateBuilder::r#type)
    /// - [`statement`](KnowledgeEntryCreateBuilder::statement)
    pub fn build(self) -> Result<KnowledgeEntryCreate, BuildError> {
        Ok(KnowledgeEntryCreate {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            statement: self
                .statement
                .ok_or_else(|| BuildError::missing_field("statement"))?,
            tags: self.tags,
            channels: self.channels,
        })
    }
}
