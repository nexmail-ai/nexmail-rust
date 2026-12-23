pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Message {
    #[serde(default)]
    pub id: String,
    /// The send it was part of
    #[serde(rename = "sendId")]
    #[serde(default)]
    pub send_id: String,
    #[serde(default)]
    pub channel: MessageChannel,
    /// How far the message got. Opens and clicks are the timestamps below.
    #[serde(default)]
    pub status: MessageStatus,
    #[serde(default)]
    pub to: String,
    #[serde(rename = "userId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(rename = "templateId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// As it was sent. Null until then when it is the template's. For a push, its title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(default)]
    pub tags: HashMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<MessageError>,
    /// A push: each phone it went to. Null for email, and before it is sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub devices: Option<Vec<MessageDevice>>,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(rename = "sentAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub sent_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "deliveredAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub delivered_at: Option<DateTime<FixedOffset>>,
    /// The first open by a person; opens by mail servers are left out
    #[serde(rename = "firstOpenedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub first_opened_at: Option<DateTime<FixedOffset>>,
    /// The first click by a person; link scanners are left out
    #[serde(rename = "firstClickedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub first_clicked_at: Option<DateTime<FixedOffset>>,
}

impl Message {
    pub fn builder() -> MessageBuilder {
        <MessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MessageBuilder {
    id: Option<String>,
    send_id: Option<String>,
    channel: Option<MessageChannel>,
    status: Option<MessageStatus>,
    to: Option<String>,
    user_id: Option<String>,
    template_id: Option<String>,
    subject: Option<String>,
    tags: Option<HashMap<String, String>>,
    error: Option<MessageError>,
    devices: Option<Vec<MessageDevice>>,
    created_at: Option<DateTime<FixedOffset>>,
    sent_at: Option<DateTime<FixedOffset>>,
    delivered_at: Option<DateTime<FixedOffset>>,
    first_opened_at: Option<DateTime<FixedOffset>>,
    first_clicked_at: Option<DateTime<FixedOffset>>,
}

impl MessageBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn send_id(mut self, value: impl Into<String>) -> Self {
        self.send_id = Some(value.into());
        self
    }

    pub fn channel(mut self, value: MessageChannel) -> Self {
        self.channel = Some(value);
        self
    }

    pub fn status(mut self, value: MessageStatus) -> Self {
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

    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn tags(mut self, value: HashMap<String, String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn error(mut self, value: MessageError) -> Self {
        self.error = Some(value);
        self
    }

    pub fn devices(mut self, value: Vec<MessageDevice>) -> Self {
        self.devices = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn sent_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.sent_at = Some(value);
        self
    }

    pub fn delivered_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.delivered_at = Some(value);
        self
    }

    pub fn first_opened_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.first_opened_at = Some(value);
        self
    }

    pub fn first_clicked_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.first_clicked_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Message`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](MessageBuilder::id)
    /// - [`send_id`](MessageBuilder::send_id)
    /// - [`channel`](MessageBuilder::channel)
    /// - [`status`](MessageBuilder::status)
    /// - [`to`](MessageBuilder::to)
    /// - [`tags`](MessageBuilder::tags)
    /// - [`created_at`](MessageBuilder::created_at)
    pub fn build(self) -> Result<Message, BuildError> {
        Ok(Message {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            send_id: self
                .send_id
                .ok_or_else(|| BuildError::missing_field("send_id"))?,
            channel: self
                .channel
                .ok_or_else(|| BuildError::missing_field("channel"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
            user_id: self.user_id,
            template_id: self.template_id,
            subject: self.subject,
            tags: self.tags.ok_or_else(|| BuildError::missing_field("tags"))?,
            error: self.error,
            devices: self.devices,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            sent_at: self.sent_at,
            delivered_at: self.delivered_at,
            first_opened_at: self.first_opened_at,
            first_clicked_at: self.first_clicked_at,
        })
    }
}
