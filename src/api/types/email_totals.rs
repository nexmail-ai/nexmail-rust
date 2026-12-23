pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EmailTotals {
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total: f64,
    /// Not sent yet
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub queued: f64,
    /// Left nexmail. For a push, Apple or Google took it; neither says whether it reached the phone.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub sent: f64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub opened: f64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub failed: f64,
    /// Why the failed ones did
    #[serde(default)]
    pub errors: HashMap<String, i64>,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub delivered: f64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub clicked: f64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub bounced: f64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub complained: f64,
}

impl EmailTotals {
    pub fn builder() -> EmailTotalsBuilder {
        <EmailTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EmailTotalsBuilder {
    total: Option<f64>,
    queued: Option<f64>,
    sent: Option<f64>,
    opened: Option<f64>,
    failed: Option<f64>,
    errors: Option<HashMap<String, i64>>,
    delivered: Option<f64>,
    clicked: Option<f64>,
    bounced: Option<f64>,
    complained: Option<f64>,
}

impl EmailTotalsBuilder {
    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn queued(mut self, value: f64) -> Self {
        self.queued = Some(value);
        self
    }

    pub fn sent(mut self, value: f64) -> Self {
        self.sent = Some(value);
        self
    }

    pub fn opened(mut self, value: f64) -> Self {
        self.opened = Some(value);
        self
    }

    pub fn failed(mut self, value: f64) -> Self {
        self.failed = Some(value);
        self
    }

    pub fn errors(mut self, value: HashMap<String, i64>) -> Self {
        self.errors = Some(value);
        self
    }

    pub fn delivered(mut self, value: f64) -> Self {
        self.delivered = Some(value);
        self
    }

    pub fn clicked(mut self, value: f64) -> Self {
        self.clicked = Some(value);
        self
    }

    pub fn bounced(mut self, value: f64) -> Self {
        self.bounced = Some(value);
        self
    }

    pub fn complained(mut self, value: f64) -> Self {
        self.complained = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EmailTotals`].
    /// This method will fail if any of the following fields are not set:
    /// - [`total`](EmailTotalsBuilder::total)
    /// - [`queued`](EmailTotalsBuilder::queued)
    /// - [`sent`](EmailTotalsBuilder::sent)
    /// - [`opened`](EmailTotalsBuilder::opened)
    /// - [`failed`](EmailTotalsBuilder::failed)
    /// - [`errors`](EmailTotalsBuilder::errors)
    /// - [`delivered`](EmailTotalsBuilder::delivered)
    /// - [`clicked`](EmailTotalsBuilder::clicked)
    /// - [`bounced`](EmailTotalsBuilder::bounced)
    /// - [`complained`](EmailTotalsBuilder::complained)
    pub fn build(self) -> Result<EmailTotals, BuildError> {
        Ok(EmailTotals {
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            queued: self
                .queued
                .ok_or_else(|| BuildError::missing_field("queued"))?,
            sent: self.sent.ok_or_else(|| BuildError::missing_field("sent"))?,
            opened: self
                .opened
                .ok_or_else(|| BuildError::missing_field("opened"))?,
            failed: self
                .failed
                .ok_or_else(|| BuildError::missing_field("failed"))?,
            errors: self
                .errors
                .ok_or_else(|| BuildError::missing_field("errors"))?,
            delivered: self
                .delivered
                .ok_or_else(|| BuildError::missing_field("delivered"))?,
            clicked: self
                .clicked
                .ok_or_else(|| BuildError::missing_field("clicked"))?,
            bounced: self
                .bounced
                .ok_or_else(|| BuildError::missing_field("bounced"))?,
            complained: self
                .complained
                .ok_or_else(|| BuildError::missing_field("complained"))?,
        })
    }
}
