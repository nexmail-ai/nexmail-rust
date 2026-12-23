pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TicketRevision {
    /// What should change about the design you were shown, in plain language. Name the target explicitly ("the hero headline", "the second product block").
    #[serde(default)]
    pub prompt: String,
}

impl TicketRevision {
    pub fn builder() -> TicketRevisionBuilder {
        <TicketRevisionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketRevisionBuilder {
    prompt: Option<String>,
}

impl TicketRevisionBuilder {
    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TicketRevision`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](TicketRevisionBuilder::prompt)
    pub fn build(self) -> Result<TicketRevision, BuildError> {
        Ok(TicketRevision {
            prompt: self
                .prompt
                .ok_or_else(|| BuildError::missing_field("prompt"))?,
        })
    }
}
