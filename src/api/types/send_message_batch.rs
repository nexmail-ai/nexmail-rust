pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SendMessageBatch {
    /// Up to 100 sends, and 1,000 people in all of them together
    #[serde(default)]
    pub sends: Vec<SendMessage>,
}

impl SendMessageBatch {
    pub fn builder() -> SendMessageBatchBuilder {
        <SendMessageBatchBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendMessageBatchBuilder {
    sends: Option<Vec<SendMessage>>,
}

impl SendMessageBatchBuilder {
    pub fn sends(mut self, value: Vec<SendMessage>) -> Self {
        self.sends = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendMessageBatch`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sends`](SendMessageBatchBuilder::sends)
    pub fn build(self) -> Result<SendMessageBatch, BuildError> {
        Ok(SendMessageBatch {
            sends: self
                .sends
                .ok_or_else(|| BuildError::missing_field("sends"))?,
        })
    }
}
