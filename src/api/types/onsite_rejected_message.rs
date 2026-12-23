pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OnsiteRejectedMessage {
    #[serde(rename = "messageId")]
    #[serde(default)]
    pub message_id: String,
    /// Why this message was not stored; 'unidentified': the browser is not known to be anyone, so the snippet keeps the event and replays it once it is
    #[serde(default)]
    pub reason: String,
}

impl OnsiteRejectedMessage {
    pub fn builder() -> OnsiteRejectedMessageBuilder {
        <OnsiteRejectedMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnsiteRejectedMessageBuilder {
    message_id: Option<String>,
    reason: Option<String>,
}

impl OnsiteRejectedMessageBuilder {
    pub fn message_id(mut self, value: impl Into<String>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`OnsiteRejectedMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message_id`](OnsiteRejectedMessageBuilder::message_id)
    /// - [`reason`](OnsiteRejectedMessageBuilder::reason)
    pub fn build(self) -> Result<OnsiteRejectedMessage, BuildError> {
        Ok(OnsiteRejectedMessage {
            message_id: self
                .message_id
                .ok_or_else(|| BuildError::missing_field("message_id"))?,
            reason: self
                .reason
                .ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
