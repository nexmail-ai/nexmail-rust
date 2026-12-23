pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AcceptedSendResponse {
    #[serde(default)]
    pub data: AcceptedSend,
}

impl AcceptedSendResponse {
    pub fn builder() -> AcceptedSendResponseBuilder {
        <AcceptedSendResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AcceptedSendResponseBuilder {
    data: Option<AcceptedSend>,
}

impl AcceptedSendResponseBuilder {
    pub fn data(mut self, value: AcceptedSend) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AcceptedSendResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](AcceptedSendResponseBuilder::data)
    pub fn build(self) -> Result<AcceptedSendResponse, BuildError> {
        Ok(AcceptedSendResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
