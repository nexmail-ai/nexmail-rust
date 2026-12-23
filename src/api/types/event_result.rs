pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventResult {
    /// Always true: the event was stored
    #[serde(default)]
    pub accepted: bool,
    /// The stored event id. With a uniqueId it is the same on every retry.
    #[serde(rename = "eventId")]
    #[serde(default)]
    pub event_id: String,
}

impl EventResult {
    pub fn builder() -> EventResultBuilder {
        <EventResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventResultBuilder {
    accepted: Option<bool>,
    event_id: Option<String>,
}

impl EventResultBuilder {
    pub fn accepted(mut self, value: bool) -> Self {
        self.accepted = Some(value);
        self
    }

    pub fn event_id(mut self, value: impl Into<String>) -> Self {
        self.event_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`accepted`](EventResultBuilder::accepted)
    /// - [`event_id`](EventResultBuilder::event_id)
    pub fn build(self) -> Result<EventResult, BuildError> {
        Ok(EventResult {
            accepted: self
                .accepted
                .ok_or_else(|| BuildError::missing_field("accepted"))?,
            event_id: self
                .event_id
                .ok_or_else(|| BuildError::missing_field("event_id"))?,
        })
    }
}
