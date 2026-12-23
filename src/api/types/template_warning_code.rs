pub use crate::prelude::*;

/// Stable machine-readable kind, safe to branch on.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TemplateWarningCode {
    #[serde(rename = "product_unresolved")]
    ProductUnresolved,
}
impl fmt::Display for TemplateWarningCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ProductUnresolved => "product_unresolved",
        };
        write!(f, "{}", s)
    }
}
