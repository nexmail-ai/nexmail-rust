pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MessageTo {
    /// The address to send to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Your own ID for this person, the one your app signs in with. With an email, the two are stored together. Alone, an email goes to the address nexmail has for them.
    #[serde(rename = "userId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

impl MessageTo {
    pub fn builder() -> MessageToBuilder {
        <MessageToBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MessageToBuilder {
    email: Option<String>,
    user_id: Option<String>,
}

impl MessageToBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MessageTo`].
    pub fn build(self) -> Result<MessageTo, BuildError> {
        Ok(MessageTo {
            email: self.email,
            user_id: self.user_id,
        })
    }
}
