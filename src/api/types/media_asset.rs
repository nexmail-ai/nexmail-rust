pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MediaAsset {
    #[serde(default)]
    pub id: String,
    /// Publicly reachable URL for this asset
    #[serde(default)]
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(rename = "altText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alt_text: Option<String>,
    /// e.g. product, lifestyle, logo
    #[serde(default)]
    pub category: String,
    /// How the asset entered the library
    #[serde(default)]
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
    #[serde(rename = "mimeType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

impl MediaAsset {
    pub fn builder() -> MediaAssetBuilder {
        <MediaAssetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MediaAssetBuilder {
    id: Option<String>,
    url: Option<String>,
    title: Option<String>,
    alt_text: Option<String>,
    category: Option<String>,
    source: Option<String>,
    width: Option<f64>,
    height: Option<f64>,
    mime_type: Option<String>,
}

impl MediaAssetBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn alt_text(mut self, value: impl Into<String>) -> Self {
        self.alt_text = Some(value.into());
        self
    }

    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    pub fn width(mut self, value: f64) -> Self {
        self.width = Some(value);
        self
    }

    pub fn height(mut self, value: f64) -> Self {
        self.height = Some(value);
        self
    }

    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MediaAsset`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](MediaAssetBuilder::id)
    /// - [`url`](MediaAssetBuilder::url)
    /// - [`category`](MediaAssetBuilder::category)
    /// - [`source`](MediaAssetBuilder::source)
    pub fn build(self) -> Result<MediaAsset, BuildError> {
        Ok(MediaAsset {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            title: self.title,
            alt_text: self.alt_text,
            category: self
                .category
                .ok_or_else(|| BuildError::missing_field("category"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            width: self.width,
            height: self.height,
            mime_type: self.mime_type,
        })
    }
}
