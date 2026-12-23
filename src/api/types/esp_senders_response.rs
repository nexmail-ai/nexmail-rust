pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EspSendersResponse {
    #[serde(default)]
    pub data: BrandSenderListResponse,
}

impl EspSendersResponse {
    pub fn builder() -> EspSendersResponseBuilder {
        <EspSendersResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspSendersResponseBuilder {
    data: Option<BrandSenderListResponse>,
}

impl EspSendersResponseBuilder {
    pub fn data(mut self, value: BrandSenderListResponse) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspSendersResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](EspSendersResponseBuilder::data)
    pub fn build(self) -> Result<EspSendersResponse, BuildError> {
        Ok(EspSendersResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
