pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AcceptedSend {
    /// For GET /sends/{sendId}
    #[serde(default)]
    pub id: String,
    /// One per person and channel, in the order of `to`
    #[serde(default)]
    pub messages: Vec<AcceptedMessage>,
}

impl AcceptedSend {
    pub fn builder() -> AcceptedSendBuilder {
        <AcceptedSendBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AcceptedSendBuilder {
    id: Option<String>,
    messages: Option<Vec<AcceptedMessage>>,
}

impl AcceptedSendBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn messages(mut self, value: Vec<AcceptedMessage>) -> Self {
        self.messages = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AcceptedSend`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AcceptedSendBuilder::id)
    /// - [`messages`](AcceptedSendBuilder::messages)
    pub fn build(self) -> Result<AcceptedSend, BuildError> {
        Ok(AcceptedSend {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            messages: self
                .messages
                .ok_or_else(|| BuildError::missing_field("messages"))?,
        })
    }
}
