pub use crate::prelude::*;

/// Where the work is, as the tickets resource reports it. Read from the same projection, so a webhook and a subsequent GET cannot disagree about one ticket.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WebhookTicketEventDataStatus {
    Queued,
    InProduction,
    InReview,
    Scheduled,
    Delivered,
    Sent,
    Missed,
    Cancelled,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WebhookTicketEventDataStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Queued => serializer.serialize_str("queued"),
            Self::InProduction => serializer.serialize_str("in_production"),
            Self::InReview => serializer.serialize_str("in_review"),
            Self::Scheduled => serializer.serialize_str("scheduled"),
            Self::Delivered => serializer.serialize_str("delivered"),
            Self::Sent => serializer.serialize_str("sent"),
            Self::Missed => serializer.serialize_str("missed"),
            Self::Cancelled => serializer.serialize_str("cancelled"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WebhookTicketEventDataStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "queued" => Ok(Self::Queued),
            "in_production" => Ok(Self::InProduction),
            "in_review" => Ok(Self::InReview),
            "scheduled" => Ok(Self::Scheduled),
            "delivered" => Ok(Self::Delivered),
            "sent" => Ok(Self::Sent),
            "missed" => Ok(Self::Missed),
            "cancelled" => Ok(Self::Cancelled),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WebhookTicketEventDataStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Queued => write!(f, "queued"),
            Self::InProduction => write!(f, "in_production"),
            Self::InReview => write!(f, "in_review"),
            Self::Scheduled => write!(f, "scheduled"),
            Self::Delivered => write!(f, "delivered"),
            Self::Sent => write!(f, "sent"),
            Self::Missed => write!(f, "missed"),
            Self::Cancelled => write!(f, "cancelled"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for WebhookTicketEventDataStatus {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
