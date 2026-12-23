pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SubscriberList {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Subscribed members
    #[serde(rename = "memberCount")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub member_count: f64,
    /// True when the list confirms signups by email (double opt-in); set in the list settings
    #[serde(rename = "doubleOptIn")]
    #[serde(default)]
    pub double_opt_in: bool,
    /// True when browser signup with the publishable key (POST /v1/public/onsite/subscribe) may add people to the list
    #[serde(rename = "openToForms")]
    #[serde(default)]
    pub open_to_forms: bool,
}

impl SubscriberList {
    pub fn builder() -> SubscriberListBuilder {
        <SubscriberListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriberListBuilder {
    id: Option<String>,
    name: Option<String>,
    member_count: Option<f64>,
    double_opt_in: Option<bool>,
    open_to_forms: Option<bool>,
}

impl SubscriberListBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn member_count(mut self, value: f64) -> Self {
        self.member_count = Some(value);
        self
    }

    pub fn double_opt_in(mut self, value: bool) -> Self {
        self.double_opt_in = Some(value);
        self
    }

    pub fn open_to_forms(mut self, value: bool) -> Self {
        self.open_to_forms = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriberList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SubscriberListBuilder::id)
    /// - [`name`](SubscriberListBuilder::name)
    /// - [`member_count`](SubscriberListBuilder::member_count)
    /// - [`double_opt_in`](SubscriberListBuilder::double_opt_in)
    /// - [`open_to_forms`](SubscriberListBuilder::open_to_forms)
    pub fn build(self) -> Result<SubscriberList, BuildError> {
        Ok(SubscriberList {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            member_count: self
                .member_count
                .ok_or_else(|| BuildError::missing_field("member_count"))?,
            double_opt_in: self
                .double_opt_in
                .ok_or_else(|| BuildError::missing_field("double_opt_in"))?,
            open_to_forms: self
                .open_to_forms
                .ok_or_else(|| BuildError::missing_field("open_to_forms"))?,
        })
    }
}
