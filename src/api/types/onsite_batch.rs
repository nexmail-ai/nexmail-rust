pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct OnsiteBatch {
    /// The brand's publishable key
    #[serde(default)]
    pub k: String,
    #[serde(default)]
    pub batch: Vec<OnsiteMessage>,
    /// The page withdrew tracking consent: the batch is dropped
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consent: Option<bool>,
    /// navigator.webdriver as the page saw it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wd: Option<bool>,
}

impl OnsiteBatch {
    pub fn builder() -> OnsiteBatchBuilder {
        <OnsiteBatchBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnsiteBatchBuilder {
    k: Option<String>,
    batch: Option<Vec<OnsiteMessage>>,
    consent: Option<bool>,
    wd: Option<bool>,
}

impl OnsiteBatchBuilder {
    pub fn k(mut self, value: impl Into<String>) -> Self {
        self.k = Some(value.into());
        self
    }

    pub fn batch(mut self, value: Vec<OnsiteMessage>) -> Self {
        self.batch = Some(value);
        self
    }

    pub fn consent(mut self, value: bool) -> Self {
        self.consent = Some(value);
        self
    }

    pub fn wd(mut self, value: bool) -> Self {
        self.wd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OnsiteBatch`].
    /// This method will fail if any of the following fields are not set:
    /// - [`k`](OnsiteBatchBuilder::k)
    /// - [`batch`](OnsiteBatchBuilder::batch)
    pub fn build(self) -> Result<OnsiteBatch, BuildError> {
        Ok(OnsiteBatch {
            k: self.k.ok_or_else(|| BuildError::missing_field("k"))?,
            batch: self
                .batch
                .ok_or_else(|| BuildError::missing_field("batch"))?,
            consent: self.consent,
            wd: self.wd,
        })
    }
}
