pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BrandSender {
    /// Saved sender id; null for the brand default, which lives on the brand profile
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Sender name
    #[serde(rename = "fromName")]
    #[serde(default)]
    pub from_name: String,
    /// Sender email address
    #[serde(rename = "fromEmail")]
    #[serde(default)]
    pub from_email: String,
    /// Reply-to address
    #[serde(rename = "replyTo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    /// The brand's default sender. At most one, always first.
    #[serde(rename = "isDefault")]
    #[serde(default)]
    pub is_default: bool,
    /// ISO 8601 time an export last sent from it
    #[serde(rename = "lastUsedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_used_at: Option<String>,
}

impl BrandSender {
    pub fn builder() -> BrandSenderBuilder {
        <BrandSenderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandSenderBuilder {
    id: Option<String>,
    from_name: Option<String>,
    from_email: Option<String>,
    reply_to: Option<String>,
    is_default: Option<bool>,
    last_used_at: Option<String>,
}

impl BrandSenderBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn from_name(mut self, value: impl Into<String>) -> Self {
        self.from_name = Some(value.into());
        self
    }

    pub fn from_email(mut self, value: impl Into<String>) -> Self {
        self.from_email = Some(value.into());
        self
    }

    pub fn reply_to(mut self, value: impl Into<String>) -> Self {
        self.reply_to = Some(value.into());
        self
    }

    pub fn is_default(mut self, value: bool) -> Self {
        self.is_default = Some(value);
        self
    }

    pub fn last_used_at(mut self, value: impl Into<String>) -> Self {
        self.last_used_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BrandSender`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from_name`](BrandSenderBuilder::from_name)
    /// - [`from_email`](BrandSenderBuilder::from_email)
    /// - [`is_default`](BrandSenderBuilder::is_default)
    pub fn build(self) -> Result<BrandSender, BuildError> {
        Ok(BrandSender {
            id: self.id,
            from_name: self
                .from_name
                .ok_or_else(|| BuildError::missing_field("from_name"))?,
            from_email: self
                .from_email
                .ok_or_else(|| BuildError::missing_field("from_email"))?,
            reply_to: self.reply_to,
            is_default: self
                .is_default
                .ok_or_else(|| BuildError::missing_field("is_default"))?,
            last_used_at: self.last_used_at,
        })
    }
}
