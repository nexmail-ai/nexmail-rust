pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BrandResponse {
    pub data: Brand,
}

impl BrandResponse {
    pub fn builder() -> BrandResponseBuilder {
        <BrandResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandResponseBuilder {
    data: Option<Brand>,
}

impl BrandResponseBuilder {
    pub fn data(mut self, value: Brand) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BrandResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](BrandResponseBuilder::data)
    pub fn build(self) -> Result<BrandResponse, BuildError> {
        Ok(BrandResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
