pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProductVariant {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "externalId")]
    #[serde(default)]
    pub external_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    #[serde(rename = "imageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
}

impl ProductVariant {
    pub fn builder() -> ProductVariantBuilder {
        <ProductVariantBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductVariantBuilder {
    id: Option<String>,
    external_id: Option<String>,
    title: Option<String>,
    price: Option<String>,
    sku: Option<String>,
    image_url: Option<String>,
}

impl ProductVariantBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn price(mut self, value: impl Into<String>) -> Self {
        self.price = Some(value.into());
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProductVariant`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ProductVariantBuilder::id)
    /// - [`external_id`](ProductVariantBuilder::external_id)
    /// - [`title`](ProductVariantBuilder::title)
    pub fn build(self) -> Result<ProductVariant, BuildError> {
        Ok(ProductVariant {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            external_id: self
                .external_id
                .ok_or_else(|| BuildError::missing_field("external_id"))?,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            price: self.price,
            sku: self.sku,
            image_url: self.image_url,
        })
    }
}
