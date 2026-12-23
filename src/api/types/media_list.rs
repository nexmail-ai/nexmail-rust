pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MediaList {
    #[serde(default)]
    pub data: Vec<MediaAsset>,
    /// Total matching records, not the size of this page
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total: f64,
    /// True when more records exist past this page
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
}

impl MediaList {
    pub fn builder() -> MediaListBuilder {
        <MediaListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MediaListBuilder {
    data: Option<Vec<MediaAsset>>,
    total: Option<f64>,
    has_more: Option<bool>,
}

impl MediaListBuilder {
    pub fn data(mut self, value: Vec<MediaAsset>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MediaList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](MediaListBuilder::data)
    /// - [`total`](MediaListBuilder::total)
    /// - [`has_more`](MediaListBuilder::has_more)
    pub fn build(self) -> Result<MediaList, BuildError> {
        Ok(MediaList {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
        })
    }
}
