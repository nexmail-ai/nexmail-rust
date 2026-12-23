pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PushEstimate {
    /// People the push would go to
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub reachable: f64,
    /// Their phones
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub devices: f64,
    /// The rest, by reason
    #[serde(default)]
    pub unreachable: HashMap<String, i64>,
}

impl PushEstimate {
    pub fn builder() -> PushEstimateBuilder {
        <PushEstimateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PushEstimateBuilder {
    reachable: Option<f64>,
    devices: Option<f64>,
    unreachable: Option<HashMap<String, i64>>,
}

impl PushEstimateBuilder {
    pub fn reachable(mut self, value: f64) -> Self {
        self.reachable = Some(value);
        self
    }

    pub fn devices(mut self, value: f64) -> Self {
        self.devices = Some(value);
        self
    }

    pub fn unreachable(mut self, value: HashMap<String, i64>) -> Self {
        self.unreachable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PushEstimate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reachable`](PushEstimateBuilder::reachable)
    /// - [`devices`](PushEstimateBuilder::devices)
    /// - [`unreachable`](PushEstimateBuilder::unreachable)
    pub fn build(self) -> Result<PushEstimate, BuildError> {
        Ok(PushEstimate {
            reachable: self
                .reachable
                .ok_or_else(|| BuildError::missing_field("reachable"))?,
            devices: self
                .devices
                .ok_or_else(|| BuildError::missing_field("devices"))?,
            unreachable: self
                .unreachable
                .ok_or_else(|| BuildError::missing_field("unreachable"))?,
        })
    }
}
