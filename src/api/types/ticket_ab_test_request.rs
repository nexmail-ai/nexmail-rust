pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TicketAbTestRequest {
    /// What to vary between the two versions. `subject_line` covers the subject and the preview text and ships one design; `hero` changes the top of the email and leaves everything below it identical; `full_design` changes the whole email. Omit it and nexmail chooses the axis from the brief.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub axis: Option<TicketAbTestRequestAxis>,
    /// What the test should settle, in your own words. Used to choose the axis when you did not name one, and to write the second version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
}

impl TicketAbTestRequest {
    pub fn builder() -> TicketAbTestRequestBuilder {
        <TicketAbTestRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketAbTestRequestBuilder {
    axis: Option<TicketAbTestRequestAxis>,
    instructions: Option<String>,
}

impl TicketAbTestRequestBuilder {
    pub fn axis(mut self, value: TicketAbTestRequestAxis) -> Self {
        self.axis = Some(value);
        self
    }

    pub fn instructions(mut self, value: impl Into<String>) -> Self {
        self.instructions = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TicketAbTestRequest`].
    pub fn build(self) -> Result<TicketAbTestRequest, BuildError> {
        Ok(TicketAbTestRequest {
            axis: self.axis,
            instructions: self.instructions,
        })
    }
}
