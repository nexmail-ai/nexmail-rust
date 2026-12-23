pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TicketDirection {
    /// A note for whoever is building this right now. Not a revision round -- see the endpoint description for the difference.
    #[serde(default)]
    pub note: String,
}

impl TicketDirection {
    pub fn builder() -> TicketDirectionBuilder {
        <TicketDirectionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketDirectionBuilder {
    note: Option<String>,
}

impl TicketDirectionBuilder {
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TicketDirection`].
    /// This method will fail if any of the following fields are not set:
    /// - [`note`](TicketDirectionBuilder::note)
    pub fn build(self) -> Result<TicketDirection, BuildError> {
        Ok(TicketDirection {
            note: self.note.ok_or_else(|| BuildError::missing_field("note"))?,
        })
    }
}
