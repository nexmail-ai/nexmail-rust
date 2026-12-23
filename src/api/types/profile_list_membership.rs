pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProfileListMembership {
    #[serde(rename = "listId")]
    #[serde(default)]
    pub list_id: String,
    #[serde(default)]
    pub name: String,
    /// pending: a double opt-in signup waiting for the person to confirm
    #[serde(default)]
    pub status: MemberStatus,
    #[serde(rename = "subscribedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub subscribed_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "unsubscribedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub unsubscribed_at: Option<DateTime<FixedOffset>>,
    /// When the pending confirmation was asked for
    #[serde(rename = "optInRequestedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub opt_in_requested_at: Option<DateTime<FixedOffset>>,
}

impl ProfileListMembership {
    pub fn builder() -> ProfileListMembershipBuilder {
        <ProfileListMembershipBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileListMembershipBuilder {
    list_id: Option<String>,
    name: Option<String>,
    status: Option<MemberStatus>,
    subscribed_at: Option<DateTime<FixedOffset>>,
    unsubscribed_at: Option<DateTime<FixedOffset>>,
    opt_in_requested_at: Option<DateTime<FixedOffset>>,
}

impl ProfileListMembershipBuilder {
    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn status(mut self, value: MemberStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn subscribed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.subscribed_at = Some(value);
        self
    }

    pub fn unsubscribed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.unsubscribed_at = Some(value);
        self
    }

    pub fn opt_in_requested_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.opt_in_requested_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileListMembership`].
    /// This method will fail if any of the following fields are not set:
    /// - [`list_id`](ProfileListMembershipBuilder::list_id)
    /// - [`name`](ProfileListMembershipBuilder::name)
    /// - [`status`](ProfileListMembershipBuilder::status)
    pub fn build(self) -> Result<ProfileListMembership, BuildError> {
        Ok(ProfileListMembership {
            list_id: self
                .list_id
                .ok_or_else(|| BuildError::missing_field("list_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            subscribed_at: self.subscribed_at,
            unsubscribed_at: self.unsubscribed_at,
            opt_in_requested_at: self.opt_in_requested_at,
        })
    }
}
