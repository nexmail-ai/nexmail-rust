pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum MessagePushBadgeOne {
    #[serde(rename = "increment")]
    Increment,
}
impl fmt::Display for MessagePushBadgeOne {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Increment => "increment",
        };
        write!(f, "{}", s)
    }
}
