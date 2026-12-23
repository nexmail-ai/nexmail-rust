pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BulkSubscribeResultItem {
    /// Position in the request
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub index: f64,
    /// The address as given, lowercased
    #[serde(default)]
    pub email: String,
    /// Null when status is failed
    #[serde(rename = "profileId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
    /// As POST /lists/{listId}/subscribe, per person: the list's opt-in setting decides subscribed or pending. failed: nothing was written for this person; see error.
    #[serde(default)]
    pub status: BulkSubscribeStatus,
    /// True when this call queued a double opt-in confirmation email
    #[serde(rename = "confirmationSent")]
    #[serde(default)]
    pub confirmation_sent: bool,
    /// True when the address still cannot be mailed
    #[serde(default)]
    pub suppressed: bool,
    #[serde(rename = "suppressionReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppression_reason: Option<String>,
    /// Reserved property keys that were not stored
    #[serde(rename = "ignoredKeys")]
    #[serde(default)]
    pub ignored_keys: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<BulkSubscribeError>,
}

impl BulkSubscribeResultItem {
    pub fn builder() -> BulkSubscribeResultItemBuilder {
        <BulkSubscribeResultItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkSubscribeResultItemBuilder {
    index: Option<f64>,
    email: Option<String>,
    profile_id: Option<String>,
    status: Option<BulkSubscribeStatus>,
    confirmation_sent: Option<bool>,
    suppressed: Option<bool>,
    suppression_reason: Option<String>,
    ignored_keys: Option<Vec<String>>,
    error: Option<BulkSubscribeError>,
}

impl BulkSubscribeResultItemBuilder {
    pub fn index(mut self, value: f64) -> Self {
        self.index = Some(value);
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn profile_id(mut self, value: impl Into<String>) -> Self {
        self.profile_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: BulkSubscribeStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn confirmation_sent(mut self, value: bool) -> Self {
        self.confirmation_sent = Some(value);
        self
    }

    pub fn suppressed(mut self, value: bool) -> Self {
        self.suppressed = Some(value);
        self
    }

    pub fn suppression_reason(mut self, value: impl Into<String>) -> Self {
        self.suppression_reason = Some(value.into());
        self
    }

    pub fn ignored_keys(mut self, value: Vec<String>) -> Self {
        self.ignored_keys = Some(value);
        self
    }

    pub fn error(mut self, value: BulkSubscribeError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkSubscribeResultItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`index`](BulkSubscribeResultItemBuilder::index)
    /// - [`email`](BulkSubscribeResultItemBuilder::email)
    /// - [`status`](BulkSubscribeResultItemBuilder::status)
    /// - [`confirmation_sent`](BulkSubscribeResultItemBuilder::confirmation_sent)
    /// - [`suppressed`](BulkSubscribeResultItemBuilder::suppressed)
    /// - [`ignored_keys`](BulkSubscribeResultItemBuilder::ignored_keys)
    pub fn build(self) -> Result<BulkSubscribeResultItem, BuildError> {
        Ok(BulkSubscribeResultItem {
            index: self
                .index
                .ok_or_else(|| BuildError::missing_field("index"))?,
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            profile_id: self.profile_id,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            confirmation_sent: self
                .confirmation_sent
                .ok_or_else(|| BuildError::missing_field("confirmation_sent"))?,
            suppressed: self
                .suppressed
                .ok_or_else(|| BuildError::missing_field("suppressed"))?,
            suppression_reason: self.suppression_reason,
            ignored_keys: self
                .ignored_keys
                .ok_or_else(|| BuildError::missing_field("ignored_keys"))?,
            error: self.error,
        })
    }
}
