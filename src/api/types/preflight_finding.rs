pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PreflightFinding {
    /// Namespaced check code, e.g. links.broken
    #[serde(default)]
    pub code: String,
    /// blocker means the email should not be sent as-is
    #[serde(default)]
    pub severity: PreflightFindingSeverity,
    #[serde(default)]
    pub message: String,
}

impl PreflightFinding {
    pub fn builder() -> PreflightFindingBuilder {
        <PreflightFindingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PreflightFindingBuilder {
    code: Option<String>,
    severity: Option<PreflightFindingSeverity>,
    message: Option<String>,
}

impl PreflightFindingBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn severity(mut self, value: PreflightFindingSeverity) -> Self {
        self.severity = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PreflightFinding`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](PreflightFindingBuilder::code)
    /// - [`severity`](PreflightFindingBuilder::severity)
    /// - [`message`](PreflightFindingBuilder::message)
    pub fn build(self) -> Result<PreflightFinding, BuildError> {
        Ok(PreflightFinding {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            severity: self
                .severity
                .ok_or_else(|| BuildError::missing_field("severity"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
