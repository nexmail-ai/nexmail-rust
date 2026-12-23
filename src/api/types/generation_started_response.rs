pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GenerationStartedResponse {
    pub data: GenerationStarted,
}

impl GenerationStartedResponse {
    pub fn builder() -> GenerationStartedResponseBuilder {
        <GenerationStartedResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GenerationStartedResponseBuilder {
    data: Option<GenerationStarted>,
}

impl GenerationStartedResponseBuilder {
    pub fn data(mut self, value: GenerationStarted) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GenerationStartedResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](GenerationStartedResponseBuilder::data)
    pub fn build(self) -> Result<GenerationStartedResponse, BuildError> {
        Ok(GenerationStartedResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
