pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TicketAbTestResultArm {
    /// Fetch it through GET /templates/{templateId}. Null while the design behind this version is still with our team.
    #[serde(rename = "templateId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// 0-based slot. 0 is the original.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub position: f64,
    /// The letter the slot is known by: A or B.
    #[serde(default)]
    pub letter: String,
    /// How many people this version was sent to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipients: Option<f64>,
    /// Unique opens.
    #[serde(rename = "uniqueOpens")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_opens: Option<f64>,
    /// Unique clicks.
    #[serde(rename = "uniqueClicks")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_clicks: Option<f64>,
    /// Orders attributed to this version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orders: Option<f64>,
    /// Revenue attributed to this version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue: Option<f64>,
    /// When these figures were last read back from your sending platform.
    #[serde(rename = "statsSyncedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats_synced_at: Option<DateTime<FixedOffset>>,
}

impl TicketAbTestResultArm {
    pub fn builder() -> TicketAbTestResultArmBuilder {
        <TicketAbTestResultArmBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketAbTestResultArmBuilder {
    template_id: Option<String>,
    position: Option<f64>,
    letter: Option<String>,
    recipients: Option<f64>,
    unique_opens: Option<f64>,
    unique_clicks: Option<f64>,
    orders: Option<f64>,
    revenue: Option<f64>,
    stats_synced_at: Option<DateTime<FixedOffset>>,
}

impl TicketAbTestResultArmBuilder {
    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
        self
    }

    pub fn position(mut self, value: f64) -> Self {
        self.position = Some(value);
        self
    }

    pub fn letter(mut self, value: impl Into<String>) -> Self {
        self.letter = Some(value.into());
        self
    }

    pub fn recipients(mut self, value: f64) -> Self {
        self.recipients = Some(value);
        self
    }

    pub fn unique_opens(mut self, value: f64) -> Self {
        self.unique_opens = Some(value);
        self
    }

    pub fn unique_clicks(mut self, value: f64) -> Self {
        self.unique_clicks = Some(value);
        self
    }

    pub fn orders(mut self, value: f64) -> Self {
        self.orders = Some(value);
        self
    }

    pub fn revenue(mut self, value: f64) -> Self {
        self.revenue = Some(value);
        self
    }

    pub fn stats_synced_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.stats_synced_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TicketAbTestResultArm`].
    /// This method will fail if any of the following fields are not set:
    /// - [`position`](TicketAbTestResultArmBuilder::position)
    /// - [`letter`](TicketAbTestResultArmBuilder::letter)
    pub fn build(self) -> Result<TicketAbTestResultArm, BuildError> {
        Ok(TicketAbTestResultArm {
            template_id: self.template_id,
            position: self
                .position
                .ok_or_else(|| BuildError::missing_field("position"))?,
            letter: self
                .letter
                .ok_or_else(|| BuildError::missing_field("letter"))?,
            recipients: self.recipients,
            unique_opens: self.unique_opens,
            unique_clicks: self.unique_clicks,
            orders: self.orders,
            revenue: self.revenue,
            stats_synced_at: self.stats_synced_at,
        })
    }
}
