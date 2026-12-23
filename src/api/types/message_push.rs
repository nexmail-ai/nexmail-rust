pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MessagePush {
    /// Left out, the phone shows your app's name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub body: String,
    /// Where a tap goes: a path in your app, or a link
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// An https link to a picture to show
    #[serde(rename = "imageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// Anything your app needs; it is handed over when the push is opened
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<HashMap<String, serde_json::Value>>,
    /// The number on your app's icon: one to show (0 removes it), or increment for one more than it has now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<MessagePushBadge>,
    /// A later push with the same collapseId replaces this one on the phone
    #[serde(rename = "collapseId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collapse_id: Option<String>,
    /// How long it is still worth delivering, for a phone that is off
    #[serde(rename = "ttlSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub ttl_seconds: Option<f64>,
}

impl MessagePush {
    pub fn builder() -> MessagePushBuilder {
        <MessagePushBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MessagePushBuilder {
    title: Option<String>,
    body: Option<String>,
    url: Option<String>,
    image_url: Option<String>,
    data: Option<HashMap<String, serde_json::Value>>,
    badge: Option<MessagePushBadge>,
    collapse_id: Option<String>,
    ttl_seconds: Option<f64>,
}

impl MessagePushBuilder {
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn body(mut self, value: impl Into<String>) -> Self {
        self.body = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    pub fn data(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn badge(mut self, value: MessagePushBadge) -> Self {
        self.badge = Some(value);
        self
    }

    pub fn collapse_id(mut self, value: impl Into<String>) -> Self {
        self.collapse_id = Some(value.into());
        self
    }

    pub fn ttl_seconds(mut self, value: f64) -> Self {
        self.ttl_seconds = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MessagePush`].
    /// This method will fail if any of the following fields are not set:
    /// - [`body`](MessagePushBuilder::body)
    pub fn build(self) -> Result<MessagePush, BuildError> {
        Ok(MessagePush {
            title: self.title,
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
            url: self.url,
            image_url: self.image_url,
            data: self.data,
            badge: self.badge,
            collapse_id: self.collapse_id,
            ttl_seconds: self.ttl_seconds,
        })
    }
}
