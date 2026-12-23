pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateListResponse {
    #[serde(default)]
    pub data: CreateListResult,
}

impl CreateListResponse {
    pub fn builder() -> CreateListResponseBuilder {
        <CreateListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateListResponseBuilder {
    data: Option<CreateListResult>,
}

impl CreateListResponseBuilder {
    pub fn data(mut self, value: CreateListResult) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateListResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](CreateListResponseBuilder::data)
    pub fn build(self) -> Result<CreateListResponse, BuildError> {
        Ok(CreateListResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
