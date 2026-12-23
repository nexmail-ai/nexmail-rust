pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TriggerExtraction {
    /// Website to extract from. Defaults to the brand website already on file.
    #[serde(rename = "websiteUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website_url: Option<String>,
}

impl TriggerExtraction {
    pub fn builder() -> TriggerExtractionBuilder {
        <TriggerExtractionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TriggerExtractionBuilder {
    website_url: Option<String>,
}

impl TriggerExtractionBuilder {
    pub fn website_url(mut self, value: impl Into<String>) -> Self {
        self.website_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TriggerExtraction`].
    pub fn build(self) -> Result<TriggerExtraction, BuildError> {
        Ok(TriggerExtraction {
            website_url: self.website_url,
        })
    }
}
