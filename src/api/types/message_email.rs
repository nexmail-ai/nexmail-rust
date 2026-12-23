pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MessageEmail {
    /// Required, unless the template has a subject line. Replaces the template's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// A nexmail template to send, instead of html and text
    #[serde(rename = "templateId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// Your own HTML. Sent exactly as written, unless you send data with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// The plain text part. Left out, it is made from the html.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Values for the dynamic fields, at most 64 KB. `{{ nx.event.order.id }}` reads data.order.id, and `{% nx.for item in nx.event.items %}{{ item.name }}{% nx.endfor %}` repeats for each of data.items, the same tags flow emails use. Values are HTML-escaped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<HashMap<String, serde_json::Value>>,
    /// The sender name. Default: the brand's. The address is always the brand's.
    #[serde(rename = "fromName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_name: Option<String>,
    /// Default: the brand's reply-to
    #[serde(rename = "replyTo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    /// Rewrite links to record clicks. Default: true for a template, false for your own html, whose links go out untouched.
    #[serde(rename = "trackClicks")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track_clicks: Option<bool>,
}

impl MessageEmail {
    pub fn builder() -> MessageEmailBuilder {
        <MessageEmailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MessageEmailBuilder {
    subject: Option<String>,
    template_id: Option<String>,
    html: Option<String>,
    text: Option<String>,
    data: Option<HashMap<String, serde_json::Value>>,
    from_name: Option<String>,
    reply_to: Option<String>,
    track_clicks: Option<bool>,
}

impl MessageEmailBuilder {
    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
        self
    }

    pub fn html(mut self, value: impl Into<String>) -> Self {
        self.html = Some(value.into());
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn data(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn from_name(mut self, value: impl Into<String>) -> Self {
        self.from_name = Some(value.into());
        self
    }

    pub fn reply_to(mut self, value: impl Into<String>) -> Self {
        self.reply_to = Some(value.into());
        self
    }

    pub fn track_clicks(mut self, value: bool) -> Self {
        self.track_clicks = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MessageEmail`].
    pub fn build(self) -> Result<MessageEmail, BuildError> {
        Ok(MessageEmail {
            subject: self.subject,
            template_id: self.template_id,
            html: self.html,
            text: self.text,
            data: self.data,
            from_name: self.from_name,
            reply_to: self.reply_to,
            track_clicks: self.track_clicks,
        })
    }
}
