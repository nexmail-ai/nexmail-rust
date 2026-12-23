pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ClickTrackingStateResponse {
    #[serde(default)]
    pub data: ClickTrackingState,
}

impl ClickTrackingStateResponse {
    pub fn builder() -> ClickTrackingStateResponseBuilder {
        <ClickTrackingStateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClickTrackingStateResponseBuilder {
    data: Option<ClickTrackingState>,
}

impl ClickTrackingStateResponseBuilder {
    pub fn data(mut self, value: ClickTrackingState) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ClickTrackingStateResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ClickTrackingStateResponseBuilder::data)
    pub fn build(self) -> Result<ClickTrackingStateResponse, BuildError> {
        Ok(ClickTrackingStateResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
