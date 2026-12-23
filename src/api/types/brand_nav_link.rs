pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BrandNavLink {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<HashMap<String, serde_json::Value>>,
}

impl BrandNavLink {
    pub fn builder() -> BrandNavLinkBuilder {
        <BrandNavLinkBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandNavLinkBuilder {
    title: Option<String>,
    url: Option<String>,
    r#type: Option<HashMap<String, serde_json::Value>>,
}

impl BrandNavLinkBuilder {
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BrandNavLink`].
    /// This method will fail if any of the following fields are not set:
    /// - [`title`](BrandNavLinkBuilder::title)
    /// - [`url`](BrandNavLinkBuilder::url)
    pub fn build(self) -> Result<BrandNavLink, BuildError> {
        Ok(BrandNavLink {
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            r#type: self.r#type,
        })
    }
}
