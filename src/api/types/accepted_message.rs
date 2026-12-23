pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AcceptedMessage {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub channel: AcceptedMessageChannel,
    /// queued, or failed when this person cannot be reached on this channel. A replay shows the status now.
    #[serde(default)]
    pub status: AcceptedMessageStatus,
    /// The address, or for a push the userId. Empty when there is no address to send to
    #[serde(default)]
    pub to: String,
    #[serde(rename = "userId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<MessageError>,
}

impl AcceptedMessage {
    pub fn builder() -> AcceptedMessageBuilder {
        <AcceptedMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AcceptedMessageBuilder {
    id: Option<String>,
    channel: Option<AcceptedMessageChannel>,
    status: Option<AcceptedMessageStatus>,
    to: Option<String>,
    user_id: Option<String>,
    error: Option<MessageError>,
}

impl AcceptedMessageBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn channel(mut self, value: AcceptedMessageChannel) -> Self {
        self.channel = Some(value);
        self
    }

    pub fn status(mut self, value: AcceptedMessageStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn error(mut self, value: MessageError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AcceptedMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AcceptedMessageBuilder::id)
    /// - [`channel`](AcceptedMessageBuilder::channel)
    /// - [`status`](AcceptedMessageBuilder::status)
    /// - [`to`](AcceptedMessageBuilder::to)
    pub fn build(self) -> Result<AcceptedMessage, BuildError> {
        Ok(AcceptedMessage {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            channel: self
                .channel
                .ok_or_else(|| BuildError::missing_field("channel"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
            user_id: self.user_id,
            error: self.error,
        })
    }
}
