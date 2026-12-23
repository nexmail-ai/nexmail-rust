pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MessageResponse {
    pub data: Message,
}

impl MessageResponse {
    pub fn builder() -> MessageResponseBuilder {
        <MessageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MessageResponseBuilder {
    data: Option<Message>,
}

impl MessageResponseBuilder {
    pub fn data(mut self, value: Message) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MessageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](MessageResponseBuilder::data)
    pub fn build(self) -> Result<MessageResponse, BuildError> {
        Ok(MessageResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
