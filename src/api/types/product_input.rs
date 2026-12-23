pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProductInput {
    /// Your identifier for this product. This is the upsert key: writing the same externalId twice updates rather than duplicates.
    #[serde(rename = "externalId")]
    #[serde(default)]
    pub external_id: String,
    #[serde(default)]
    pub title: String,
    /// Product description; HTML is accepted
    #[serde(rename = "bodyHtml")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_html: Option<String>,
    /// Product page URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
    #[serde(rename = "productType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ProductImage>>,
    /// Whether the product is active
    #[serde(rename = "isActive")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<ProductVariantInput>>,
}

impl ProductInput {
    pub fn builder() -> ProductInputBuilder {
        <ProductInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductInputBuilder {
    external_id: Option<String>,
    title: Option<String>,
    body_html: Option<String>,
    url: Option<String>,
    handle: Option<String>,
    vendor: Option<String>,
    product_type: Option<String>,
    tags: Option<Vec<String>>,
    images: Option<Vec<ProductImage>>,
    is_active: Option<bool>,
    variants: Option<Vec<ProductVariantInput>>,
}

impl ProductInputBuilder {
    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn body_html(mut self, value: impl Into<String>) -> Self {
        self.body_html = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn handle(mut self, value: impl Into<String>) -> Self {
        self.handle = Some(value.into());
        self
    }

    pub fn vendor(mut self, value: impl Into<String>) -> Self {
        self.vendor = Some(value.into());
        self
    }

    pub fn product_type(mut self, value: impl Into<String>) -> Self {
        self.product_type = Some(value.into());
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn images(mut self, value: Vec<ProductImage>) -> Self {
        self.images = Some(value);
        self
    }

    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    pub fn variants(mut self, value: Vec<ProductVariantInput>) -> Self {
        self.variants = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProductInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`external_id`](ProductInputBuilder::external_id)
    /// - [`title`](ProductInputBuilder::title)
    pub fn build(self) -> Result<ProductInput, BuildError> {
        Ok(ProductInput {
            external_id: self
                .external_id
                .ok_or_else(|| BuildError::missing_field("external_id"))?,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            body_html: self.body_html,
            url: self.url,
            handle: self.handle,
            vendor: self.vendor,
            product_type: self.product_type,
            tags: self.tags,
            images: self.images,
            is_active: self.is_active,
            variants: self.variants,
        })
    }
}
