pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TicketUpdate {
    /// The new send date, `YYYY-MM-DD`, in the brand's time zone.
    #[serde(rename = "sendDate")]
    #[serde(default)]
    pub send_date: String,
    /// Local send time, `HH:mm`. Omitted keeps the current time.
    #[serde(rename = "sendTime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_time: Option<String>,
    /// Deprecated and ignored. A date inside the production lead time is always accepted; the field is still read so existing callers do not fail validation.
    #[serde(rename = "confirmRush")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm_rush: Option<bool>,
    /// For a ticket already `scheduled` in your sending platform: `true` moves the campaign there to the new time too, `false` moves only the nexmail date. Omitted on a scheduled ticket, the request answers 409 with reason `WG_PLATFORM_MOVE_DECISION_REQUIRED`. If the platform refuses the new time, everything is left as it was (502, `WG_PLATFORM_MOVE_FAILED`).
    #[serde(rename = "moveAtPlatform")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_at_platform: Option<bool>,
}

impl TicketUpdate {
    pub fn builder() -> TicketUpdateBuilder {
        <TicketUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketUpdateBuilder {
    send_date: Option<String>,
    send_time: Option<String>,
    confirm_rush: Option<bool>,
    move_at_platform: Option<bool>,
}

impl TicketUpdateBuilder {
    pub fn send_date(mut self, value: impl Into<String>) -> Self {
        self.send_date = Some(value.into());
        self
    }

    pub fn send_time(mut self, value: impl Into<String>) -> Self {
        self.send_time = Some(value.into());
        self
    }

    pub fn confirm_rush(mut self, value: bool) -> Self {
        self.confirm_rush = Some(value);
        self
    }

    pub fn move_at_platform(mut self, value: bool) -> Self {
        self.move_at_platform = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TicketUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`send_date`](TicketUpdateBuilder::send_date)
    pub fn build(self) -> Result<TicketUpdate, BuildError> {
        Ok(TicketUpdate {
            send_date: self
                .send_date
                .ok_or_else(|| BuildError::missing_field("send_date"))?,
            send_time: self.send_time,
            confirm_rush: self.confirm_rush,
            move_at_platform: self.move_at_platform,
        })
    }
}
