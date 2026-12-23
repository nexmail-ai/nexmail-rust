pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EmailEstimate {
    /// People the email would go to
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub reachable: f64,
    /// The rest, by reason
    #[serde(default)]
    pub unreachable: HashMap<String, i64>,
}

impl EmailEstimate {
    pub fn builder() -> EmailEstimateBuilder {
        <EmailEstimateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EmailEstimateBuilder {
    reachable: Option<f64>,
    unreachable: Option<HashMap<String, i64>>,
}

impl EmailEstimateBuilder {
    pub fn reachable(mut self, value: f64) -> Self {
        self.reachable = Some(value);
        self
    }

    pub fn unreachable(mut self, value: HashMap<String, i64>) -> Self {
        self.unreachable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EmailEstimate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reachable`](EmailEstimateBuilder::reachable)
    /// - [`unreachable`](EmailEstimateBuilder::unreachable)
    pub fn build(self) -> Result<EmailEstimate, BuildError> {
        Ok(EmailEstimate {
            reachable: self
                .reachable
                .ok_or_else(|| BuildError::missing_field("reachable"))?,
            unreachable: self
                .unreachable
                .ok_or_else(|| BuildError::missing_field("unreachable"))?,
        })
    }
}
