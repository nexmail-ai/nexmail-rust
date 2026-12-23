pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EspAudience {
    /// Audience id, as passed to campaign creation
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// 'list' or 'segment'
    #[serde(default)]
    pub r#type: String,
    /// Profiles in the audience when the ESP reports it
    #[serde(rename = "memberCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub member_count: Option<f64>,
}

impl EspAudience {
    pub fn builder() -> EspAudienceBuilder {
        <EspAudienceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspAudienceBuilder {
    id: Option<String>,
    name: Option<String>,
    r#type: Option<String>,
    member_count: Option<f64>,
}

impl EspAudienceBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn member_count(mut self, value: f64) -> Self {
        self.member_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspAudience`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](EspAudienceBuilder::id)
    /// - [`name`](EspAudienceBuilder::name)
    /// - [`r#type`](EspAudienceBuilder::r#type)
    pub fn build(self) -> Result<EspAudience, BuildError> {
        Ok(EspAudience {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            member_count: self.member_count,
        })
    }
}
