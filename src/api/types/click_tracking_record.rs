pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ClickTrackingRecord {
    pub r#type: ClickTrackingRecordType,
    /// Fully qualified host name, e.g. click.mail.brand.com
    #[serde(default)]
    pub name: String,
    /// The host name without the apex, for DNS providers that want only the host part
    #[serde(rename = "relativeName")]
    #[serde(default)]
    pub relative_name: String,
    /// What the record points at
    #[serde(default)]
    pub value: String,
}

impl ClickTrackingRecord {
    pub fn builder() -> ClickTrackingRecordBuilder {
        <ClickTrackingRecordBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClickTrackingRecordBuilder {
    r#type: Option<ClickTrackingRecordType>,
    name: Option<String>,
    relative_name: Option<String>,
    value: Option<String>,
}

impl ClickTrackingRecordBuilder {
    pub fn r#type(mut self, value: ClickTrackingRecordType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn relative_name(mut self, value: impl Into<String>) -> Self {
        self.relative_name = Some(value.into());
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ClickTrackingRecord`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](ClickTrackingRecordBuilder::r#type)
    /// - [`name`](ClickTrackingRecordBuilder::name)
    /// - [`relative_name`](ClickTrackingRecordBuilder::relative_name)
    /// - [`value`](ClickTrackingRecordBuilder::value)
    pub fn build(self) -> Result<ClickTrackingRecord, BuildError> {
        Ok(ClickTrackingRecord {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            relative_name: self
                .relative_name
                .ok_or_else(|| BuildError::missing_field("relative_name"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
