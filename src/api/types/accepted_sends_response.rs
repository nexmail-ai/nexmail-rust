pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AcceptedSendsResponse {
    #[serde(default)]
    pub data: AcceptedSends,
}

impl AcceptedSendsResponse {
    pub fn builder() -> AcceptedSendsResponseBuilder {
        <AcceptedSendsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AcceptedSendsResponseBuilder {
    data: Option<AcceptedSends>,
}

impl AcceptedSendsResponseBuilder {
    pub fn data(mut self, value: AcceptedSends) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AcceptedSendsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](AcceptedSendsResponseBuilder::data)
    pub fn build(self) -> Result<AcceptedSendsResponse, BuildError> {
        Ok(AcceptedSendsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
