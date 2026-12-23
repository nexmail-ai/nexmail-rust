pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EspAddOmnichannelPathResponse {
    #[serde(default)]
    pub data: AddOmnichannelPathResponse,
}

impl EspAddOmnichannelPathResponse {
    pub fn builder() -> EspAddOmnichannelPathResponseBuilder {
        <EspAddOmnichannelPathResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspAddOmnichannelPathResponseBuilder {
    data: Option<AddOmnichannelPathResponse>,
}

impl EspAddOmnichannelPathResponseBuilder {
    pub fn data(mut self, value: AddOmnichannelPathResponse) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspAddOmnichannelPathResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](EspAddOmnichannelPathResponseBuilder::data)
    pub fn build(self) -> Result<EspAddOmnichannelPathResponse, BuildError> {
        Ok(EspAddOmnichannelPathResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
