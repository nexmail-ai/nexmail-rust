pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TicketList {
    #[serde(default)]
    pub data: Vec<Ticket>,
    /// Total matching records, not the size of this page
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total: f64,
    /// True when more records exist past this page
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
}

impl TicketList {
    pub fn builder() -> TicketListBuilder {
        <TicketListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketListBuilder {
    data: Option<Vec<Ticket>>,
    total: Option<f64>,
    has_more: Option<bool>,
}

impl TicketListBuilder {
    pub fn data(mut self, value: Vec<Ticket>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TicketList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](TicketListBuilder::data)
    /// - [`total`](TicketListBuilder::total)
    /// - [`has_more`](TicketListBuilder::has_more)
    pub fn build(self) -> Result<TicketList, BuildError> {
        Ok(TicketList {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
        })
    }
}
