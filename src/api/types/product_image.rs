pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProductImage {
    #[serde(default)]
    pub src: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
}

impl ProductImage {
    pub fn builder() -> ProductImageBuilder {
        <ProductImageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductImageBuilder {
    src: Option<String>,
    alt: Option<String>,
}

impl ProductImageBuilder {
    pub fn src(mut self, value: impl Into<String>) -> Self {
        self.src = Some(value.into());
        self
    }

    pub fn alt(mut self, value: impl Into<String>) -> Self {
        self.alt = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProductImage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`src`](ProductImageBuilder::src)
    pub fn build(self) -> Result<ProductImage, BuildError> {
        Ok(ProductImage {
            src: self.src.ok_or_else(|| BuildError::missing_field("src"))?,
            alt: self.alt,
        })
    }
}
