pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TicketCreatedResponse {
    pub data: TicketCreated,
}

impl TicketCreatedResponse {
    pub fn builder() -> TicketCreatedResponseBuilder {
        <TicketCreatedResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketCreatedResponseBuilder {
    data: Option<TicketCreated>,
}

impl TicketCreatedResponseBuilder {
    pub fn data(mut self, value: TicketCreated) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TicketCreatedResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](TicketCreatedResponseBuilder::data)
    pub fn build(self) -> Result<TicketCreatedResponse, BuildError> {
        Ok(TicketCreatedResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
