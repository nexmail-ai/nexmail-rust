pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PreflightSummary {
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub blockers: f64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub warnings: f64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub infos: f64,
}

impl PreflightSummary {
    pub fn builder() -> PreflightSummaryBuilder {
        <PreflightSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PreflightSummaryBuilder {
    blockers: Option<f64>,
    warnings: Option<f64>,
    infos: Option<f64>,
}

impl PreflightSummaryBuilder {
    pub fn blockers(mut self, value: f64) -> Self {
        self.blockers = Some(value);
        self
    }

    pub fn warnings(mut self, value: f64) -> Self {
        self.warnings = Some(value);
        self
    }

    pub fn infos(mut self, value: f64) -> Self {
        self.infos = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PreflightSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`blockers`](PreflightSummaryBuilder::blockers)
    /// - [`warnings`](PreflightSummaryBuilder::warnings)
    /// - [`infos`](PreflightSummaryBuilder::infos)
    pub fn build(self) -> Result<PreflightSummary, BuildError> {
        Ok(PreflightSummary {
            blockers: self
                .blockers
                .ok_or_else(|| BuildError::missing_field("blockers"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
            infos: self
                .infos
                .ok_or_else(|| BuildError::missing_field("infos"))?,
        })
    }
}
