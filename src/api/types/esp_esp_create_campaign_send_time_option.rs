pub use crate::prelude::*;

/// Rejected when the provider does not advertise the option.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EspCreateCampaignSendTimeOption {
    Scheduled,
    SmartSendTime,
    SendNow,
    TimezoneOptimized,
    Throttled,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EspCreateCampaignSendTimeOption {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Scheduled => serializer.serialize_str("scheduled"),
            Self::SmartSendTime => serializer.serialize_str("smart_send_time"),
            Self::SendNow => serializer.serialize_str("send_now"),
            Self::TimezoneOptimized => serializer.serialize_str("timezone_optimized"),
            Self::Throttled => serializer.serialize_str("throttled"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EspCreateCampaignSendTimeOption {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "scheduled" => Ok(Self::Scheduled),
            "smart_send_time" => Ok(Self::SmartSendTime),
            "send_now" => Ok(Self::SendNow),
            "timezone_optimized" => Ok(Self::TimezoneOptimized),
            "throttled" => Ok(Self::Throttled),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EspCreateCampaignSendTimeOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scheduled => write!(f, "scheduled"),
            Self::SmartSendTime => write!(f, "smart_send_time"),
            Self::SendNow => write!(f, "send_now"),
            Self::TimezoneOptimized => write!(f, "timezone_optimized"),
            Self::Throttled => write!(f, "throttled"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for EspCreateCampaignSendTimeOption {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
