pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProductResponse {
    #[serde(default)]
    pub data: Product,
}

impl ProductResponse {
    pub fn builder() -> ProductResponseBuilder {
        <ProductResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductResponseBuilder {
    data: Option<Product>,
}

impl ProductResponseBuilder {
    pub fn data(mut self, value: Product) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProductResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ProductResponseBuilder::data)
    pub fn build(self) -> Result<ProductResponse, BuildError> {
        Ok(ProductResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
