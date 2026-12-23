pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProductVariantInput {
    /// Your identifier for this variant. Upserts match on it.
    #[serde(rename = "externalId")]
    #[serde(default)]
    pub external_id: String,
    #[serde(default)]
    pub title: String,
    /// Price in major units
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price: Option<f64>,
    #[serde(rename = "currencyCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Whether the variant is purchasable
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<bool>,
    /// Image URL for this specific variant
    #[serde(rename = "imageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
}

impl ProductVariantInput {
    pub fn builder() -> ProductVariantInputBuilder {
        <ProductVariantInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductVariantInputBuilder {
    external_id: Option<String>,
    title: Option<String>,
    price: Option<f64>,
    currency_code: Option<String>,
    sku: Option<String>,
    available: Option<bool>,
    image_url: Option<String>,
}

impl ProductVariantInputBuilder {
    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn price(mut self, value: f64) -> Self {
        self.price = Some(value);
        self
    }

    pub fn currency_code(mut self, value: impl Into<String>) -> Self {
        self.currency_code = Some(value.into());
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn available(mut self, value: bool) -> Self {
        self.available = Some(value);
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProductVariantInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`external_id`](ProductVariantInputBuilder::external_id)
    /// - [`title`](ProductVariantInputBuilder::title)
    pub fn build(self) -> Result<ProductVariantInput, BuildError> {
        Ok(ProductVariantInput {
            external_id: self
                .external_id
                .ok_or_else(|| BuildError::missing_field("external_id"))?,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            price: self.price,
            currency_code: self.currency_code,
            sku: self.sku,
            available: self.available,
            image_url: self.image_url,
        })
    }
}
