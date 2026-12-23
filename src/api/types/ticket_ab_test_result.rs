pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TicketAbTestResult {
    /// Where the test is.
    #[serde(default)]
    pub status: TicketAbTestResultStatus,
    #[serde(rename = "decidedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decided_at: Option<DateTime<FixedOffset>>,
    /// What settled it: our own significance math, your platform reporting its own pick, or the window closing. Null while pending.
    #[serde(rename = "decidedBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<TicketAbTestResultDecidedBy>,
    /// The metric the test is judged on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub criteria: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub winner: Option<TicketAbTestWinner>,
    /// Every version that went out, in slot order.
    #[serde(default)]
    pub arms: Vec<TicketAbTestResultArm>,
}

impl TicketAbTestResult {
    pub fn builder() -> TicketAbTestResultBuilder {
        <TicketAbTestResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketAbTestResultBuilder {
    status: Option<TicketAbTestResultStatus>,
    decided_at: Option<DateTime<FixedOffset>>,
    decided_by: Option<TicketAbTestResultDecidedBy>,
    criteria: Option<String>,
    winner: Option<TicketAbTestWinner>,
    arms: Option<Vec<TicketAbTestResultArm>>,
}

impl TicketAbTestResultBuilder {
    pub fn status(mut self, value: TicketAbTestResultStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn decided_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.decided_at = Some(value);
        self
    }

    pub fn decided_by(mut self, value: TicketAbTestResultDecidedBy) -> Self {
        self.decided_by = Some(value);
        self
    }

    pub fn criteria(mut self, value: impl Into<String>) -> Self {
        self.criteria = Some(value.into());
        self
    }

    pub fn winner(mut self, value: TicketAbTestWinner) -> Self {
        self.winner = Some(value);
        self
    }

    pub fn arms(mut self, value: Vec<TicketAbTestResultArm>) -> Self {
        self.arms = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TicketAbTestResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](TicketAbTestResultBuilder::status)
    /// - [`arms`](TicketAbTestResultBuilder::arms)
    pub fn build(self) -> Result<TicketAbTestResult, BuildError> {
        Ok(TicketAbTestResult {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            decided_at: self.decided_at,
            decided_by: self.decided_by,
            criteria: self.criteria,
            winner: self.winner,
            arms: self.arms.ok_or_else(|| BuildError::missing_field("arms"))?,
        })
    }
}
