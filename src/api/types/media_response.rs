pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MediaResponse {
    #[serde(default)]
    pub data: MediaAsset,
}

impl MediaResponse {
    pub fn builder() -> MediaResponseBuilder {
        <MediaResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MediaResponseBuilder {
    data: Option<MediaAsset>,
}

impl MediaResponseBuilder {
    pub fn data(mut self, value: MediaAsset) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MediaResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](MediaResponseBuilder::data)
    pub fn build(self) -> Result<MediaResponse, BuildError> {
        Ok(MediaResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
