pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TicketResponse {
    pub data: Ticket,
}

impl TicketResponse {
    pub fn builder() -> TicketResponseBuilder {
        <TicketResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketResponseBuilder {
    data: Option<Ticket>,
}

impl TicketResponseBuilder {
    pub fn data(mut self, value: Ticket) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TicketResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](TicketResponseBuilder::data)
    pub fn build(self) -> Result<TicketResponse, BuildError> {
        Ok(TicketResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
