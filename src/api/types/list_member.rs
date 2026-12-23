pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListMember {
    #[serde(rename = "profileId")]
    #[serde(default)]
    pub profile_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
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
    /// When the person first joined the list
    #[serde(rename = "joinedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub joined_at: DateTime<FixedOffset>,
}

impl ListMember {
    pub fn builder() -> ListMemberBuilder {
        <ListMemberBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMemberBuilder {
    profile_id: Option<String>,
    email: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    status: Option<MemberStatus>,
    subscribed_at: Option<DateTime<FixedOffset>>,
    unsubscribed_at: Option<DateTime<FixedOffset>>,
    joined_at: Option<DateTime<FixedOffset>>,
}

impl ListMemberBuilder {
    pub fn profile_id(mut self, value: impl Into<String>) -> Self {
        self.profile_id = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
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

    pub fn joined_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.joined_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListMember`].
    /// This method will fail if any of the following fields are not set:
    /// - [`profile_id`](ListMemberBuilder::profile_id)
    /// - [`status`](ListMemberBuilder::status)
    /// - [`joined_at`](ListMemberBuilder::joined_at)
    pub fn build(self) -> Result<ListMember, BuildError> {
        Ok(ListMember {
            profile_id: self
                .profile_id
                .ok_or_else(|| BuildError::missing_field("profile_id"))?,
            email: self.email,
            first_name: self.first_name,
            last_name: self.last_name,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            subscribed_at: self.subscribed_at,
            unsubscribed_at: self.unsubscribed_at,
            joined_at: self
                .joined_at
                .ok_or_else(|| BuildError::missing_field("joined_at"))?,
        })
    }
}
