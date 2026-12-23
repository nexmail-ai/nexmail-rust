pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ImportMedia {
    /// Publicly reachable URL of the image to import. Fetched server-side.
    #[serde(default)]
    pub url: String,
    /// Display title for the asset
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Library category, e.g. product, lifestyle, logo. Defaults to lifestyle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Tags to attach
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl ImportMedia {
    pub fn builder() -> ImportMediaBuilder {
        <ImportMediaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ImportMediaBuilder {
    url: Option<String>,
    title: Option<String>,
    category: Option<String>,
    tags: Option<Vec<String>>,
}

impl ImportMediaBuilder {
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ImportMedia`].
    /// This method will fail if any of the following fields are not set:
    /// - [`url`](ImportMediaBuilder::url)
    pub fn build(self) -> Result<ImportMedia, BuildError> {
        Ok(ImportMedia {
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            title: self.title,
            category: self.category,
            tags: self.tags,
        })
    }
}
