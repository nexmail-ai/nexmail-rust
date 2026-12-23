pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BulkSubscribe {
    /// 1 to 100 people. An address given twice is handled once and reported for each.
    #[serde(default)]
    pub profiles: Vec<BulkSubscribeProfile>,
    /// Consent proof for everyone in the call who has none of their own
    #[serde(default)]
    pub consent: Consent,
}

impl BulkSubscribe {
    pub fn builder() -> BulkSubscribeBuilder {
        <BulkSubscribeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkSubscribeBuilder {
    profiles: Option<Vec<BulkSubscribeProfile>>,
    consent: Option<Consent>,
}

impl BulkSubscribeBuilder {
    pub fn profiles(mut self, value: Vec<BulkSubscribeProfile>) -> Self {
        self.profiles = Some(value);
        self
    }

    pub fn consent(mut self, value: Consent) -> Self {
        self.consent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkSubscribe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`profiles`](BulkSubscribeBuilder::profiles)
    /// - [`consent`](BulkSubscribeBuilder::consent)
    pub fn build(self) -> Result<BulkSubscribe, BuildError> {
        Ok(BulkSubscribe {
            profiles: self
                .profiles
                .ok_or_else(|| BuildError::missing_field("profiles"))?,
            consent: self
                .consent
                .ok_or_else(|| BuildError::missing_field("consent"))?,
        })
    }
}
