pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BrandSenderListResponse {
    /// The brand default first, then saved senders, most recently used first
    #[serde(default)]
    pub senders: Vec<BrandSender>,
}

impl BrandSenderListResponse {
    pub fn builder() -> BrandSenderListResponseBuilder {
        <BrandSenderListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandSenderListResponseBuilder {
    senders: Option<Vec<BrandSender>>,
}

impl BrandSenderListResponseBuilder {
    pub fn senders(mut self, value: Vec<BrandSender>) -> Self {
        self.senders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BrandSenderListResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`senders`](BrandSenderListResponseBuilder::senders)
    pub fn build(self) -> Result<BrandSenderListResponse, BuildError> {
        Ok(BrandSenderListResponse {
            senders: self
                .senders
                .ok_or_else(|| BuildError::missing_field("senders"))?,
        })
    }
}
