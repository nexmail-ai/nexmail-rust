pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Event {
    /// The metric name, e.g. 'Signed Up'. Flows triggered by this metric start for the profile. A brand may send at most 200 distinct names; names nexmail writes itself (email engagement, bounces, subscribes and unsubscribes) are refused.
    #[serde(default)]
    pub metric: String,
    /// Who did it. Upserted like POST /profiles.
    #[serde(default)]
    pub profile: EventProfile,
    /// Event payload, any JSON object up to 32768 bytes serialized. Stored with the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<HashMap<String, serde_json::Value>>,
    /// Monetary value of the event, if any (stored to 2 decimals)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub value: Option<f64>,
    /// When it happened, ISO 8601. Defaults to now. At most 5 minutes in the future and 30 days in the past.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub time: Option<DateTime<FixedOffset>>,
    /// Your id for this event. A retry with the same uniqueId is accepted, stored once, and starts no flow a second time. Without it every call is a new event.
    #[serde(rename = "uniqueId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_id: Option<String>,
}

impl Event {
    pub fn builder() -> EventBuilder {
        <EventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventBuilder {
    metric: Option<String>,
    profile: Option<EventProfile>,
    properties: Option<HashMap<String, serde_json::Value>>,
    value: Option<f64>,
    time: Option<DateTime<FixedOffset>>,
    unique_id: Option<String>,
}

impl EventBuilder {
    pub fn metric(mut self, value: impl Into<String>) -> Self {
        self.metric = Some(value.into());
        self
    }

    pub fn profile(mut self, value: EventProfile) -> Self {
        self.profile = Some(value);
        self
    }

    pub fn properties(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.properties = Some(value);
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn time(mut self, value: DateTime<FixedOffset>) -> Self {
        self.time = Some(value);
        self
    }

    pub fn unique_id(mut self, value: impl Into<String>) -> Self {
        self.unique_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Event`].
    /// This method will fail if any of the following fields are not set:
    /// - [`metric`](EventBuilder::metric)
    /// - [`profile`](EventBuilder::profile)
    pub fn build(self) -> Result<Event, BuildError> {
        Ok(Event {
            metric: self
                .metric
                .ok_or_else(|| BuildError::missing_field("metric"))?,
            profile: self
                .profile
                .ok_or_else(|| BuildError::missing_field("profile"))?,
            properties: self.properties,
            value: self.value,
            time: self.time,
            unique_id: self.unique_id,
        })
    }
}
