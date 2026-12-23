pub use crate::prelude::*;

/// When 'auto', appends a minimal unsubscribe footer if the template has none
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EspCreateCampaignComplianceFooter {
    #[serde(rename = "auto")]
    Auto,
}
impl fmt::Display for EspCreateCampaignComplianceFooter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Auto => "auto",
        };
        write!(f, "{}", s)
    }
}
