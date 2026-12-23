pub use crate::prelude::*;

/// When 'auto', a minimal unsubscribe footer is appended if the template has no working unsubscribe link, instead of rejecting the export.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EspExportTemplateComplianceFooter {
    #[serde(rename = "auto")]
    Auto,
}
impl fmt::Display for EspExportTemplateComplianceFooter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Auto => "auto",
        };
        write!(f, "{}", s)
    }
}
