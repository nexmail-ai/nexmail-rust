pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SendEstimate {
    /// People in `to`, each counted once
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub people: f64,
    /// Those at least one channel would reach
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub reachable: f64,
    /// The channels you asked about
    #[serde(default)]
    pub channels: EstimateChannels,
}

impl SendEstimate {
    pub fn builder() -> SendEstimateBuilder {
        <SendEstimateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendEstimateBuilder {
    people: Option<f64>,
    reachable: Option<f64>,
    channels: Option<EstimateChannels>,
}

impl SendEstimateBuilder {
    pub fn people(mut self, value: f64) -> Self {
        self.people = Some(value);
        self
    }

    pub fn reachable(mut self, value: f64) -> Self {
        self.reachable = Some(value);
        self
    }

    pub fn channels(mut self, value: EstimateChannels) -> Self {
        self.channels = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendEstimate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`people`](SendEstimateBuilder::people)
    /// - [`reachable`](SendEstimateBuilder::reachable)
    /// - [`channels`](SendEstimateBuilder::channels)
    pub fn build(self) -> Result<SendEstimate, BuildError> {
        Ok(SendEstimate {
            people: self
                .people
                .ok_or_else(|| BuildError::missing_field("people"))?,
            reachable: self
                .reachable
                .ok_or_else(|| BuildError::missing_field("reachable"))?,
            channels: self
                .channels
                .ok_or_else(|| BuildError::missing_field("channels"))?,
        })
    }
}
