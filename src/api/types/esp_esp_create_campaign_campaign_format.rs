pub use crate::prelude::*;

/// 'omnichannel' creates a multi-channel campaign (Klaviyo omnichannel) the brand can add SMS or push messages to in the ESP. Only for providers whose capabilities.campaign.supportsOmnichannel is true (else 400 OMNICHANNEL_UNSUPPORTED). Always creates a new campaign, left as a draft unless publishAfterCreate is set.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EspCreateCampaignCampaignFormat {
    Single,
    Omnichannel,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EspCreateCampaignCampaignFormat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Single => serializer.serialize_str("single"),
            Self::Omnichannel => serializer.serialize_str("omnichannel"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EspCreateCampaignCampaignFormat {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "single" => Ok(Self::Single),
            "omnichannel" => Ok(Self::Omnichannel),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EspCreateCampaignCampaignFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Single => write!(f, "single"),
            Self::Omnichannel => write!(f, "omnichannel"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for EspCreateCampaignCampaignFormat {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
