pub use crate::prelude::*;

/// identify only: 'customer' when the traits are the store's logged-in customer as the page carried them (the nexmail Shopify pixel). Such an identify never moves a browser already linked to someone else.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum OnsiteMessageVia {
    #[serde(rename = "customer")]
    Customer,
}
impl fmt::Display for OnsiteMessageVia {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Customer => "customer",
        };
        write!(f, "{}", s)
    }
}
