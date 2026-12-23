pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UserDevice {
    #[serde(default)]
    pub platform: UserDevicePlatform,
    #[serde(rename = "deviceModel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_model: Option<String>,
    #[serde(rename = "osVersion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os_version: Option<String>,
    #[serde(rename = "appVersion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
    #[serde(default)]
    pub permission: UserDevicePermission,
    /// Whether a push would show on it
    #[serde(default)]
    pub reachable: bool,
    #[serde(rename = "lastSeenAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub last_seen_at: DateTime<FixedOffset>,
}

impl UserDevice {
    pub fn builder() -> UserDeviceBuilder {
        <UserDeviceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserDeviceBuilder {
    platform: Option<UserDevicePlatform>,
    device_model: Option<String>,
    os_version: Option<String>,
    app_version: Option<String>,
    permission: Option<UserDevicePermission>,
    reachable: Option<bool>,
    last_seen_at: Option<DateTime<FixedOffset>>,
}

impl UserDeviceBuilder {
    pub fn platform(mut self, value: UserDevicePlatform) -> Self {
        self.platform = Some(value);
        self
    }

    pub fn device_model(mut self, value: impl Into<String>) -> Self {
        self.device_model = Some(value.into());
        self
    }

    pub fn os_version(mut self, value: impl Into<String>) -> Self {
        self.os_version = Some(value.into());
        self
    }

    pub fn app_version(mut self, value: impl Into<String>) -> Self {
        self.app_version = Some(value.into());
        self
    }

    pub fn permission(mut self, value: UserDevicePermission) -> Self {
        self.permission = Some(value);
        self
    }

    pub fn reachable(mut self, value: bool) -> Self {
        self.reachable = Some(value);
        self
    }

    pub fn last_seen_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_seen_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserDevice`].
    /// This method will fail if any of the following fields are not set:
    /// - [`platform`](UserDeviceBuilder::platform)
    /// - [`permission`](UserDeviceBuilder::permission)
    /// - [`reachable`](UserDeviceBuilder::reachable)
    /// - [`last_seen_at`](UserDeviceBuilder::last_seen_at)
    pub fn build(self) -> Result<UserDevice, BuildError> {
        Ok(UserDevice {
            platform: self
                .platform
                .ok_or_else(|| BuildError::missing_field("platform"))?,
            device_model: self.device_model,
            os_version: self.os_version,
            app_version: self.app_version,
            permission: self
                .permission
                .ok_or_else(|| BuildError::missing_field("permission"))?,
            reachable: self
                .reachable
                .ok_or_else(|| BuildError::missing_field("reachable"))?,
            last_seen_at: self
                .last_seen_at
                .ok_or_else(|| BuildError::missing_field("last_seen_at"))?,
        })
    }
}
