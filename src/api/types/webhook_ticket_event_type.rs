pub use crate::prelude::*;

/// Which moment this is. Every change to a ticket's public status is announced: the named types cover the moments worth a name, and anything else that moves the status arrives as ticket.status_changed.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WebhookTicketEventType {
    TicketStarted,
    TicketPublished,
    TicketRevised,
    TicketRevisionOpened,
    TicketApproved,
    TicketDelivered,
    TicketScheduled,
    TicketSent,
    TicketBlocked,
    TicketUnblocked,
    TicketCancelled,
    TicketMissed,
    TicketStatusChanged,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WebhookTicketEventType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::TicketStarted => serializer.serialize_str("ticket.started"),
            Self::TicketPublished => serializer.serialize_str("ticket.published"),
            Self::TicketRevised => serializer.serialize_str("ticket.revised"),
            Self::TicketRevisionOpened => serializer.serialize_str("ticket.revision_opened"),
            Self::TicketApproved => serializer.serialize_str("ticket.approved"),
            Self::TicketDelivered => serializer.serialize_str("ticket.delivered"),
            Self::TicketScheduled => serializer.serialize_str("ticket.scheduled"),
            Self::TicketSent => serializer.serialize_str("ticket.sent"),
            Self::TicketBlocked => serializer.serialize_str("ticket.blocked"),
            Self::TicketUnblocked => serializer.serialize_str("ticket.unblocked"),
            Self::TicketCancelled => serializer.serialize_str("ticket.cancelled"),
            Self::TicketMissed => serializer.serialize_str("ticket.missed"),
            Self::TicketStatusChanged => serializer.serialize_str("ticket.status_changed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WebhookTicketEventType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ticket.started" => Ok(Self::TicketStarted),
            "ticket.published" => Ok(Self::TicketPublished),
            "ticket.revised" => Ok(Self::TicketRevised),
            "ticket.revision_opened" => Ok(Self::TicketRevisionOpened),
            "ticket.approved" => Ok(Self::TicketApproved),
            "ticket.delivered" => Ok(Self::TicketDelivered),
            "ticket.scheduled" => Ok(Self::TicketScheduled),
            "ticket.sent" => Ok(Self::TicketSent),
            "ticket.blocked" => Ok(Self::TicketBlocked),
            "ticket.unblocked" => Ok(Self::TicketUnblocked),
            "ticket.cancelled" => Ok(Self::TicketCancelled),
            "ticket.missed" => Ok(Self::TicketMissed),
            "ticket.status_changed" => Ok(Self::TicketStatusChanged),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WebhookTicketEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TicketStarted => write!(f, "ticket.started"),
            Self::TicketPublished => write!(f, "ticket.published"),
            Self::TicketRevised => write!(f, "ticket.revised"),
            Self::TicketRevisionOpened => write!(f, "ticket.revision_opened"),
            Self::TicketApproved => write!(f, "ticket.approved"),
            Self::TicketDelivered => write!(f, "ticket.delivered"),
            Self::TicketScheduled => write!(f, "ticket.scheduled"),
            Self::TicketSent => write!(f, "ticket.sent"),
            Self::TicketBlocked => write!(f, "ticket.blocked"),
            Self::TicketUnblocked => write!(f, "ticket.unblocked"),
            Self::TicketCancelled => write!(f, "ticket.cancelled"),
            Self::TicketMissed => write!(f, "ticket.missed"),
            Self::TicketStatusChanged => write!(f, "ticket.status_changed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for WebhookTicketEventType {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
