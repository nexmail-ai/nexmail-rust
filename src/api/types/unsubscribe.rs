pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Unsubscribe {
    #[serde(default)]
    pub email: String,
}

impl Unsubscribe {
    pub fn builder() -> UnsubscribeBuilder {
        <UnsubscribeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UnsubscribeBuilder {
    email: Option<String>,
}

impl UnsubscribeBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Unsubscribe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](UnsubscribeBuilder::email)
    pub fn build(self) -> Result<Unsubscribe, BuildError> {
        Ok(Unsubscribe {
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
        })
    }
}
