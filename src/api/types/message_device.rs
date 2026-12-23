pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MessageDevice {
    #[serde(default)]
    pub platform: MessageDevicePlatform,
    #[serde(default)]
    pub status: MessageDeviceStatus,
    /// Apple's or Google's own code
    #[serde(rename = "errorCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
}

impl MessageDevice {
    pub fn builder() -> MessageDeviceBuilder {
        <MessageDeviceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MessageDeviceBuilder {
    platform: Option<MessageDevicePlatform>,
    status: Option<MessageDeviceStatus>,
    error_code: Option<String>,
}

impl MessageDeviceBuilder {
    pub fn platform(mut self, value: MessageDevicePlatform) -> Self {
        self.platform = Some(value);
        self
    }

    pub fn status(mut self, value: MessageDeviceStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn error_code(mut self, value: impl Into<String>) -> Self {
        self.error_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MessageDevice`].
    /// This method will fail if any of the following fields are not set:
    /// - [`platform`](MessageDeviceBuilder::platform)
    /// - [`status`](MessageDeviceBuilder::status)
    pub fn build(self) -> Result<MessageDevice, BuildError> {
        Ok(MessageDevice {
            platform: self
                .platform
                .ok_or_else(|| BuildError::missing_field("platform"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            error_code: self.error_code,
        })
    }
}
