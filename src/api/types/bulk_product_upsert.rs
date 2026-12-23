pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BulkProductUpsert {
    /// Products to upsert. Max 500 per request.
    #[serde(default)]
    pub products: Vec<ProductInput>,
}

impl BulkProductUpsert {
    pub fn builder() -> BulkProductUpsertBuilder {
        <BulkProductUpsertBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkProductUpsertBuilder {
    products: Option<Vec<ProductInput>>,
}

impl BulkProductUpsertBuilder {
    pub fn products(mut self, value: Vec<ProductInput>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkProductUpsert`].
    /// This method will fail if any of the following fields are not set:
    /// - [`products`](BulkProductUpsertBuilder::products)
    pub fn build(self) -> Result<BulkProductUpsert, BuildError> {
        Ok(BulkProductUpsert {
            products: self
                .products
                .ok_or_else(|| BuildError::missing_field("products"))?,
        })
    }
}
