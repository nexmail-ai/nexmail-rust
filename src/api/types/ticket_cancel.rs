pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TicketCancel {
    /// Why it is being called off. Recorded on the ticket for our team.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Archive the design out of My Emails. Unset archives it when it has never been exported or used elsewhere and keeps it otherwise; true answers 400 if it cannot be archived; false keeps it.
    #[serde(rename = "archiveTemplate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive_template: Option<bool>,
}

impl TicketCancel {
    pub fn builder() -> TicketCancelBuilder {
        <TicketCancelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketCancelBuilder {
    reason: Option<String>,
    archive_template: Option<bool>,
}

impl TicketCancelBuilder {
    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn archive_template(mut self, value: bool) -> Self {
        self.archive_template = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TicketCancel`].
    pub fn build(self) -> Result<TicketCancel, BuildError> {
        Ok(TicketCancel {
            reason: self.reason,
            archive_template: self.archive_template,
        })
    }
}
