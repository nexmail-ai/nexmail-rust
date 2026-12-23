pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct OnsiteIngestResult {
    /// Messages stored or applied
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub accepted: f64,
    /// Messages whose messageId was already seen
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub duplicates: f64,
    /// Set when the whole batch was dropped without error
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropped: Option<OnsiteIngestResultDropped>,
    #[serde(default)]
    pub rejected: Vec<OnsiteRejectedMessage>,
    /// A browser in this batch is known to be someone (identified now, or linked for this batch's events)
    #[serde(default)]
    pub known: bool,
}

impl OnsiteIngestResult {
    pub fn builder() -> OnsiteIngestResultBuilder {
        <OnsiteIngestResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnsiteIngestResultBuilder {
    accepted: Option<f64>,
    duplicates: Option<f64>,
    dropped: Option<OnsiteIngestResultDropped>,
    rejected: Option<Vec<OnsiteRejectedMessage>>,
    known: Option<bool>,
}

impl OnsiteIngestResultBuilder {
    pub fn accepted(mut self, value: f64) -> Self {
        self.accepted = Some(value);
        self
    }

    pub fn duplicates(mut self, value: f64) -> Self {
        self.duplicates = Some(value);
        self
    }

    pub fn dropped(mut self, value: OnsiteIngestResultDropped) -> Self {
        self.dropped = Some(value);
        self
    }

    pub fn rejected(mut self, value: Vec<OnsiteRejectedMessage>) -> Self {
        self.rejected = Some(value);
        self
    }

    pub fn known(mut self, value: bool) -> Self {
        self.known = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OnsiteIngestResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`accepted`](OnsiteIngestResultBuilder::accepted)
    /// - [`duplicates`](OnsiteIngestResultBuilder::duplicates)
    /// - [`rejected`](OnsiteIngestResultBuilder::rejected)
    /// - [`known`](OnsiteIngestResultBuilder::known)
    pub fn build(self) -> Result<OnsiteIngestResult, BuildError> {
        Ok(OnsiteIngestResult {
            accepted: self
                .accepted
                .ok_or_else(|| BuildError::missing_field("accepted"))?,
            duplicates: self
                .duplicates
                .ok_or_else(|| BuildError::missing_field("duplicates"))?,
            dropped: self.dropped,
            rejected: self
                .rejected
                .ok_or_else(|| BuildError::missing_field("rejected"))?,
            known: self
                .known
                .ok_or_else(|| BuildError::missing_field("known"))?,
        })
    }
}
