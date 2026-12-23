pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum SendMessageTo {
    MessageTo(MessageTo),

    MessageToList(Vec<MessageTo>),
}

impl SendMessageTo {
    pub fn is_message_to(&self) -> bool {
        matches!(self, Self::MessageTo(_))
    }

    pub fn is_message_to_list(&self) -> bool {
        matches!(self, Self::MessageToList(_))
    }

    pub fn as_message_to(&self) -> Option<&MessageTo> {
        match self {
            Self::MessageTo(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_message_to(self) -> Option<MessageTo> {
        match self {
            Self::MessageTo(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_message_to_list(&self) -> Option<&Vec<MessageTo>> {
        match self {
            Self::MessageToList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_message_to_list(self) -> Option<Vec<MessageTo>> {
        match self {
            Self::MessageToList(value) => Some(value),
            _ => None,
        }
    }
}
