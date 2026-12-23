pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OnsiteMessage {
    pub r#type: OnsiteMessageType,
    /// The browser id the snippet minted (cookie nx_aid)
    #[serde(rename = "anonymousId")]
    #[serde(default)]
    pub anonymous_id: String,
    /// Unique per message; a repeated messageId is stored once
    #[serde(rename = "messageId")]
    #[serde(default)]
    pub message_id: String,
    /// track only: the metric. 'Viewed Product', 'Added to Cart' and 'Started Checkout' are read as commerce events; orders and forms are refused from a browser.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// At most 8 KB serialized. page: url, title, referrer (stored without query, except utm_*).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<HashMap<String, serde_json::Value>>,
    /// identify only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traits: Option<OnsiteTraits>,
    /// identify only: nx_p from an email link
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// identify only: 'customer' when the traits are the store's logged-in customer as the page carried them (the nexmail Shopify pixel). Such an identify never moves a browser already linked to someone else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<OnsiteMessageVia>,
    /// When it happened; more than a day off becomes the receive time
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub time: Option<DateTime<FixedOffset>>,
    /// Monetary value (cart value, price)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub value: Option<f64>,
    /// Replayed from the browser once it is known: may be dated up to 7 days back (older is refused) and starts no flow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backfill: Option<bool>,
}

impl OnsiteMessage {
    pub fn builder() -> OnsiteMessageBuilder {
        <OnsiteMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnsiteMessageBuilder {
    r#type: Option<OnsiteMessageType>,
    anonymous_id: Option<String>,
    message_id: Option<String>,
    event: Option<String>,
    properties: Option<HashMap<String, serde_json::Value>>,
    traits: Option<OnsiteTraits>,
    token: Option<String>,
    via: Option<OnsiteMessageVia>,
    time: Option<DateTime<FixedOffset>>,
    value: Option<f64>,
    backfill: Option<bool>,
}

impl OnsiteMessageBuilder {
    pub fn r#type(mut self, value: OnsiteMessageType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn anonymous_id(mut self, value: impl Into<String>) -> Self {
        self.anonymous_id = Some(value.into());
        self
    }

    pub fn message_id(mut self, value: impl Into<String>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    pub fn event(mut self, value: impl Into<String>) -> Self {
        self.event = Some(value.into());
        self
    }

    pub fn properties(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.properties = Some(value);
        self
    }

    pub fn traits(mut self, value: OnsiteTraits) -> Self {
        self.traits = Some(value);
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn via(mut self, value: OnsiteMessageVia) -> Self {
        self.via = Some(value);
        self
    }

    pub fn time(mut self, value: DateTime<FixedOffset>) -> Self {
        self.time = Some(value);
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn backfill(mut self, value: bool) -> Self {
        self.backfill = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OnsiteMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](OnsiteMessageBuilder::r#type)
    /// - [`anonymous_id`](OnsiteMessageBuilder::anonymous_id)
    /// - [`message_id`](OnsiteMessageBuilder::message_id)
    pub fn build(self) -> Result<OnsiteMessage, BuildError> {
        Ok(OnsiteMessage {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            anonymous_id: self
                .anonymous_id
                .ok_or_else(|| BuildError::missing_field("anonymous_id"))?,
            message_id: self
                .message_id
                .ok_or_else(|| BuildError::missing_field("message_id"))?,
            event: self.event,
            properties: self.properties,
            traits: self.traits,
            token: self.token,
            via: self.via,
            time: self.time,
            value: self.value,
            backfill: self.backfill,
        })
    }
}
