pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PrivacyRequest {
    #[serde(rename = "requestId")]
    #[serde(default)]
    pub request_id: String,
    /// processing: the profile data is already gone; the person's events are deleted within about 20 minutes. completed: everything is deleted. failed: the event deletion kept failing after repeated attempts (the profile data is still gone); contact support with the request id.
    #[serde(default)]
    pub status: PrivacyRequestStatus,
    /// Profile rows of the person that were deleted
    #[serde(rename = "profilesDeleted")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub profiles_deleted: f64,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// When the events were deleted
    #[serde(rename = "eventsDeletedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub events_deleted_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "completedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub completed_at: Option<DateTime<FixedOffset>>,
}

impl PrivacyRequest {
    pub fn builder() -> PrivacyRequestBuilder {
        <PrivacyRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PrivacyRequestBuilder {
    request_id: Option<String>,
    status: Option<PrivacyRequestStatus>,
    profiles_deleted: Option<f64>,
    created_at: Option<DateTime<FixedOffset>>,
    events_deleted_at: Option<DateTime<FixedOffset>>,
    completed_at: Option<DateTime<FixedOffset>>,
}

impl PrivacyRequestBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: PrivacyRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn profiles_deleted(mut self, value: f64) -> Self {
        self.profiles_deleted = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn events_deleted_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.events_deleted_at = Some(value);
        self
    }

    pub fn completed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.completed_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PrivacyRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request_id`](PrivacyRequestBuilder::request_id)
    /// - [`status`](PrivacyRequestBuilder::status)
    /// - [`profiles_deleted`](PrivacyRequestBuilder::profiles_deleted)
    /// - [`created_at`](PrivacyRequestBuilder::created_at)
    pub fn build(self) -> Result<PrivacyRequest, BuildError> {
        Ok(PrivacyRequest {
            request_id: self
                .request_id
                .ok_or_else(|| BuildError::missing_field("request_id"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            profiles_deleted: self
                .profiles_deleted
                .ok_or_else(|| BuildError::missing_field("profiles_deleted"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            events_deleted_at: self.events_deleted_at,
            completed_at: self.completed_at,
        })
    }
}
