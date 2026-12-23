pub use crate::prelude::*;

/// When 'auto', a minimal live unsubscribe footer is appended if the template has none, instead of rejecting with NO_UNSUBSCRIBE_LINK.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EspAddOmnichannelPathComplianceFooter {
    #[serde(rename = "auto")]
    Auto,
}
impl fmt::Display for EspAddOmnichannelPathComplianceFooter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Auto => "auto",
        };
        write!(f, "{}", s)
    }
}
