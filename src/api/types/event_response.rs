pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventResponse {
    #[serde(default)]
    pub data: EventResult,
}

impl EventResponse {
    pub fn builder() -> EventResponseBuilder {
        <EventResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventResponseBuilder {
    data: Option<EventResult>,
}

impl EventResponseBuilder {
    pub fn data(mut self, value: EventResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EventResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](EventResponseBuilder::data)
    pub fn build(self) -> Result<EventResponse, BuildError> {
        Ok(EventResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
