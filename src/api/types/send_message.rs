pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SendMessage {
    /// One person, or a list of up to 1,000. Each gets a message of their own and never sees the others; someone named twice gets one.
    pub to: SendMessageTo,
    /// Sent to every phone the person is signed in on. All of it together may be 4 KB, Apple's and Google's limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub push: Option<MessagePush>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<MessageEmail>,
    /// With both push and email. all: each person gets both. first_reachable: the push, and the email only for people with no phone that takes pushes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deliver: Option<SendMessageDeliver>,
    /// Up to 10 labels of your own, to filter by and to find in webhooks. Names up to 64 characters, values up to 256.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<HashMap<String, String>>,
    /// For login codes and password resets: the content is deleted as soon as the message is sent or fails, and is never shown in nexmail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensitive: Option<bool>,
}

impl SendMessage {
    pub fn builder() -> SendMessageBuilder {
        <SendMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendMessageBuilder {
    to: Option<SendMessageTo>,
    push: Option<MessagePush>,
    email: Option<MessageEmail>,
    deliver: Option<SendMessageDeliver>,
    tags: Option<HashMap<String, String>>,
    sensitive: Option<bool>,
}

impl SendMessageBuilder {
    pub fn to(mut self, value: SendMessageTo) -> Self {
        self.to = Some(value);
        self
    }

    pub fn push(mut self, value: MessagePush) -> Self {
        self.push = Some(value);
        self
    }

    pub fn email(mut self, value: MessageEmail) -> Self {
        self.email = Some(value);
        self
    }

    pub fn deliver(mut self, value: SendMessageDeliver) -> Self {
        self.deliver = Some(value);
        self
    }

    pub fn tags(mut self, value: HashMap<String, String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn sensitive(mut self, value: bool) -> Self {
        self.sensitive = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`to`](SendMessageBuilder::to)
    pub fn build(self) -> Result<SendMessage, BuildError> {
        Ok(SendMessage {
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
            push: self.push,
            email: self.email,
            deliver: self.deliver,
            tags: self.tags,
            sensitive: self.sensitive,
        })
    }
}
