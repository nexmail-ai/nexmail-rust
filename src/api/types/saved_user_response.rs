pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SavedUserResponse {
    #[serde(default)]
    pub data: SavedUser,
}

impl SavedUserResponse {
    pub fn builder() -> SavedUserResponseBuilder {
        <SavedUserResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SavedUserResponseBuilder {
    data: Option<SavedUser>,
}

impl SavedUserResponseBuilder {
    pub fn data(mut self, value: SavedUser) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SavedUserResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](SavedUserResponseBuilder::data)
    pub fn build(self) -> Result<SavedUserResponse, BuildError> {
        Ok(SavedUserResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
