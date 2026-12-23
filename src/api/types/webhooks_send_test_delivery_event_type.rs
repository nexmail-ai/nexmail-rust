pub use crate::prelude::*;

/// Event type to send. Defaults to ping. Sending a real type delivers a payload with placeholder data, so use it to exercise your routing rather than your business logic.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SendTestDeliveryEventType {
    BrandExtractionCompleted,
    BrandExtractionFailed,
    EmailGenerated,
    EmailGenerationFailed,
    EmailUpdated,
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
    MessageSent,
    MessageDelivered,
    MessageBounced,
    MessageComplained,
    MessageOpened,
    MessageClicked,
    MessageFailed,
    Ping,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SendTestDeliveryEventType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::BrandExtractionCompleted => {
                serializer.serialize_str("brand.extraction.completed")
            }
            Self::BrandExtractionFailed => serializer.serialize_str("brand.extraction.failed"),
            Self::EmailGenerated => serializer.serialize_str("email.generated"),
            Self::EmailGenerationFailed => serializer.serialize_str("email.generation.failed"),
            Self::EmailUpdated => serializer.serialize_str("email.updated"),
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
            Self::MessageSent => serializer.serialize_str("message.sent"),
            Self::MessageDelivered => serializer.serialize_str("message.delivered"),
            Self::MessageBounced => serializer.serialize_str("message.bounced"),
            Self::MessageComplained => serializer.serialize_str("message.complained"),
            Self::MessageOpened => serializer.serialize_str("message.opened"),
            Self::MessageClicked => serializer.serialize_str("message.clicked"),
            Self::MessageFailed => serializer.serialize_str("message.failed"),
            Self::Ping => serializer.serialize_str("ping"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SendTestDeliveryEventType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "brand.extraction.completed" => Ok(Self::BrandExtractionCompleted),
            "brand.extraction.failed" => Ok(Self::BrandExtractionFailed),
            "email.generated" => Ok(Self::EmailGenerated),
            "email.generation.failed" => Ok(Self::EmailGenerationFailed),
            "email.updated" => Ok(Self::EmailUpdated),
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
            "message.sent" => Ok(Self::MessageSent),
            "message.delivered" => Ok(Self::MessageDelivered),
            "message.bounced" => Ok(Self::MessageBounced),
            "message.complained" => Ok(Self::MessageComplained),
            "message.opened" => Ok(Self::MessageOpened),
            "message.clicked" => Ok(Self::MessageClicked),
            "message.failed" => Ok(Self::MessageFailed),
            "ping" => Ok(Self::Ping),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SendTestDeliveryEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BrandExtractionCompleted => write!(f, "brand.extraction.completed"),
            Self::BrandExtractionFailed => write!(f, "brand.extraction.failed"),
            Self::EmailGenerated => write!(f, "email.generated"),
            Self::EmailGenerationFailed => write!(f, "email.generation.failed"),
            Self::EmailUpdated => write!(f, "email.updated"),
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
            Self::MessageSent => write!(f, "message.sent"),
            Self::MessageDelivered => write!(f, "message.delivered"),
            Self::MessageBounced => write!(f, "message.bounced"),
            Self::MessageComplained => write!(f, "message.complained"),
            Self::MessageOpened => write!(f, "message.opened"),
            Self::MessageClicked => write!(f, "message.clicked"),
            Self::MessageFailed => write!(f, "message.failed"),
            Self::Ping => write!(f, "ping"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for SendTestDeliveryEventType {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
