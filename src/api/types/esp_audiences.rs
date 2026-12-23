pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EspAudiences {
    #[serde(default)]
    pub lists: Vec<EspAudience>,
    #[serde(default)]
    pub segments: Vec<EspAudience>,
}

impl EspAudiences {
    pub fn builder() -> EspAudiencesBuilder {
        <EspAudiencesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspAudiencesBuilder {
    lists: Option<Vec<EspAudience>>,
    segments: Option<Vec<EspAudience>>,
}

impl EspAudiencesBuilder {
    pub fn lists(mut self, value: Vec<EspAudience>) -> Self {
        self.lists = Some(value);
        self
    }

    pub fn segments(mut self, value: Vec<EspAudience>) -> Self {
        self.segments = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspAudiences`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lists`](EspAudiencesBuilder::lists)
    /// - [`segments`](EspAudiencesBuilder::segments)
    pub fn build(self) -> Result<EspAudiences, BuildError> {
        Ok(EspAudiences {
            lists: self
                .lists
                .ok_or_else(|| BuildError::missing_field("lists"))?,
            segments: self
                .segments
                .ok_or_else(|| BuildError::missing_field("segments"))?,
        })
    }
}
