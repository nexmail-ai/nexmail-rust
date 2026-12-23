pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SendingDnsRecord {
    pub r#type: SendingDnsRecordType,
    /// Fully qualified host name to create the record at
    #[serde(default)]
    pub name: String,
    /// The host name without the apex, for DNS providers that want only the host part (one label too long under two-part suffixes such as .co.uk)
    #[serde(rename = "relativeName")]
    #[serde(default)]
    pub relative_name: String,
    /// Record value, exactly as it must be published (for MX, the host without the priority)
    #[serde(default)]
    pub value: String,
    /// MX priority
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub priority: Option<f64>,
    #[serde(default)]
    pub purpose: SendingDnsRecordPurpose,
    /// False for DMARC, a recommendation that verification never waits on
    #[serde(default)]
    pub required: bool,
    /// As of the last check: DKIM, MX and SPF from the email provider, DMARC from a DNS lookup (verified when covered, not_checked when no record was found)
    #[serde(default)]
    pub status: SendingDnsRecordStatus,
    /// A line about the record, e.g. "Covered by brand.com's DMARC record"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl SendingDnsRecord {
    pub fn builder() -> SendingDnsRecordBuilder {
        <SendingDnsRecordBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendingDnsRecordBuilder {
    r#type: Option<SendingDnsRecordType>,
    name: Option<String>,
    relative_name: Option<String>,
    value: Option<String>,
    priority: Option<f64>,
    purpose: Option<SendingDnsRecordPurpose>,
    required: Option<bool>,
    status: Option<SendingDnsRecordStatus>,
    note: Option<String>,
}

impl SendingDnsRecordBuilder {
    pub fn r#type(mut self, value: SendingDnsRecordType) -> Self {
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

    pub fn priority(mut self, value: f64) -> Self {
        self.priority = Some(value);
        self
    }

    pub fn purpose(mut self, value: SendingDnsRecordPurpose) -> Self {
        self.purpose = Some(value);
        self
    }

    pub fn required(mut self, value: bool) -> Self {
        self.required = Some(value);
        self
    }

    pub fn status(mut self, value: SendingDnsRecordStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SendingDnsRecord`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](SendingDnsRecordBuilder::r#type)
    /// - [`name`](SendingDnsRecordBuilder::name)
    /// - [`relative_name`](SendingDnsRecordBuilder::relative_name)
    /// - [`value`](SendingDnsRecordBuilder::value)
    /// - [`purpose`](SendingDnsRecordBuilder::purpose)
    /// - [`required`](SendingDnsRecordBuilder::required)
    /// - [`status`](SendingDnsRecordBuilder::status)
    pub fn build(self) -> Result<SendingDnsRecord, BuildError> {
        Ok(SendingDnsRecord {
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
            priority: self.priority,
            purpose: self
                .purpose
                .ok_or_else(|| BuildError::missing_field("purpose"))?,
            required: self
                .required
                .ok_or_else(|| BuildError::missing_field("required"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            note: self.note,
        })
    }
}
