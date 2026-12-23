pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum MessagePushBadge {
    Integer(i64),

    MessagePushBadgeOne(MessagePushBadgeOne),
}

impl MessagePushBadge {
    pub fn is_integer(&self) -> bool {
        matches!(self, Self::Integer(_))
    }

    pub fn is_message_push_badge_one(&self) -> bool {
        matches!(self, Self::MessagePushBadgeOne(_))
    }

    pub fn as_integer(&self) -> Option<&i64> {
        match self {
            Self::Integer(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_integer(self) -> Option<i64> {
        match self {
            Self::Integer(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_message_push_badge_one(&self) -> Option<&MessagePushBadgeOne> {
        match self {
            Self::MessagePushBadgeOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_message_push_badge_one(self) -> Option<MessagePushBadgeOne> {
        match self {
            Self::MessagePushBadgeOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for MessagePushBadge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer(value) => write!(f, "{}", value),
            Self::MessagePushBadgeOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
