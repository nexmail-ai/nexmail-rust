pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkSubscribeError {
    /// properties_too_large, or internal_error (retrying the call is safe)
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub message: String,
}

impl BulkSubscribeError {
    pub fn builder() -> BulkSubscribeErrorBuilder {
        <BulkSubscribeErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkSubscribeErrorBuilder {
    code: Option<String>,
    message: Option<String>,
}

impl BulkSubscribeErrorBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BulkSubscribeError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](BulkSubscribeErrorBuilder::code)
    /// - [`message`](BulkSubscribeErrorBuilder::message)
    pub fn build(self) -> Result<BulkSubscribeError, BuildError> {
        Ok(BulkSubscribeError {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
