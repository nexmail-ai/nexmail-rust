pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SendTotals {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// Messages per channel. Each step counts everything that got at least that far, so an opened message is also counted as sent.
    #[serde(default)]
    pub channels: SendChannels,
}

impl SendTotals {
    pub fn builder() -> SendTotalsBuilder {
        <SendTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendTotalsBuilder {
    id: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
    channels: Option<SendChannels>,
}

impl SendTotalsBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn channels(mut self, value: SendChannels) -> Self {
        self.channels = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendTotals`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SendTotalsBuilder::id)
    /// - [`created_at`](SendTotalsBuilder::created_at)
    /// - [`channels`](SendTotalsBuilder::channels)
    pub fn build(self) -> Result<SendTotals, BuildError> {
        Ok(SendTotals {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            channels: self
                .channels
                .ok_or_else(|| BuildError::missing_field("channels"))?,
        })
    }
}
