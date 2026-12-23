pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TicketAbTestWinner {
    /// Fetch it through GET /templates/{templateId}. Null while that design is still with our team.
    #[serde(rename = "templateId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// 0-based slot. 0 is the original.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub position: f64,
    /// The letter the slot is known by: A or B.
    #[serde(default)]
    pub letter: String,
}

impl TicketAbTestWinner {
    pub fn builder() -> TicketAbTestWinnerBuilder {
        <TicketAbTestWinnerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketAbTestWinnerBuilder {
    template_id: Option<String>,
    position: Option<f64>,
    letter: Option<String>,
}

impl TicketAbTestWinnerBuilder {
    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
        self
    }

    pub fn position(mut self, value: f64) -> Self {
        self.position = Some(value);
        self
    }

    pub fn letter(mut self, value: impl Into<String>) -> Self {
        self.letter = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TicketAbTestWinner`].
    /// This method will fail if any of the following fields are not set:
    /// - [`position`](TicketAbTestWinnerBuilder::position)
    /// - [`letter`](TicketAbTestWinnerBuilder::letter)
    pub fn build(self) -> Result<TicketAbTestWinner, BuildError> {
        Ok(TicketAbTestWinner {
            template_id: self.template_id,
            position: self
                .position
                .ok_or_else(|| BuildError::missing_field("position"))?,
            letter: self
                .letter
                .ok_or_else(|| BuildError::missing_field("letter"))?,
        })
    }
}
