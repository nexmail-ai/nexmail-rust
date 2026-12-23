pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TicketVariant {
    /// Fetch it through GET /templates/{templateId}
    #[serde(rename = "templateId")]
    #[serde(default)]
    pub template_id: String,
    /// 0-based slot. 0 is the original.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub position: f64,
    /// The letter the slot is known by: A or B.
    #[serde(default)]
    pub letter: String,
}

impl TicketVariant {
    pub fn builder() -> TicketVariantBuilder {
        <TicketVariantBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketVariantBuilder {
    template_id: Option<String>,
    position: Option<f64>,
    letter: Option<String>,
}

impl TicketVariantBuilder {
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

    /// Consumes the builder and constructs a [`TicketVariant`].
    /// This method will fail if any of the following fields are not set:
    /// - [`template_id`](TicketVariantBuilder::template_id)
    /// - [`position`](TicketVariantBuilder::position)
    /// - [`letter`](TicketVariantBuilder::letter)
    pub fn build(self) -> Result<TicketVariant, BuildError> {
        Ok(TicketVariant {
            template_id: self
                .template_id
                .ok_or_else(|| BuildError::missing_field("template_id"))?,
            position: self
                .position
                .ok_or_else(|| BuildError::missing_field("position"))?,
            letter: self
                .letter
                .ok_or_else(|| BuildError::missing_field("letter"))?,
        })
    }
}
