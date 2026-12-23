pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PreflightResult {
    /// False when any blocker was raised
    #[serde(default)]
    pub passed: bool,
    #[serde(default)]
    pub status: PreflightResultStatus,
    #[serde(default)]
    pub summary: PreflightSummary,
    #[serde(default)]
    pub findings: Vec<PreflightFinding>,
}

impl PreflightResult {
    pub fn builder() -> PreflightResultBuilder {
        <PreflightResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PreflightResultBuilder {
    passed: Option<bool>,
    status: Option<PreflightResultStatus>,
    summary: Option<PreflightSummary>,
    findings: Option<Vec<PreflightFinding>>,
}

impl PreflightResultBuilder {
    pub fn passed(mut self, value: bool) -> Self {
        self.passed = Some(value);
        self
    }

    pub fn status(mut self, value: PreflightResultStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn summary(mut self, value: PreflightSummary) -> Self {
        self.summary = Some(value);
        self
    }

    pub fn findings(mut self, value: Vec<PreflightFinding>) -> Self {
        self.findings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PreflightResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`passed`](PreflightResultBuilder::passed)
    /// - [`status`](PreflightResultBuilder::status)
    /// - [`summary`](PreflightResultBuilder::summary)
    /// - [`findings`](PreflightResultBuilder::findings)
    pub fn build(self) -> Result<PreflightResult, BuildError> {
        Ok(PreflightResult {
            passed: self
                .passed
                .ok_or_else(|| BuildError::missing_field("passed"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            summary: self
                .summary
                .ok_or_else(|| BuildError::missing_field("summary"))?,
            findings: self
                .findings
                .ok_or_else(|| BuildError::missing_field("findings"))?,
        })
    }
}
