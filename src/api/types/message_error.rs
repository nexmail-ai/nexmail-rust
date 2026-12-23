pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MessageError {
    /// recipient_not_found, send_failed or provider_rejected. Email: recipient_suppressed, domain_not_ready, template_not_found, template_invalid, subject_missing, content_missing, bounced or complained. Push: no_device, device_unregistered, expired, provider_timeout, credentials_missing or credentials_refused. More may be added.
    #[serde(default)]
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl MessageError {
    pub fn builder() -> MessageErrorBuilder {
        <MessageErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MessageErrorBuilder {
    code: Option<String>,
    message: Option<String>,
}

impl MessageErrorBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MessageError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](MessageErrorBuilder::code)
    pub fn build(self) -> Result<MessageError, BuildError> {
        Ok(MessageError {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            message: self.message,
        })
    }
}
