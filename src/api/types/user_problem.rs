pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserProblem {
    /// A stable code, e.g. unprocessable
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub message: String,
}

impl UserProblem {
    pub fn builder() -> UserProblemBuilder {
        <UserProblemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserProblemBuilder {
    code: Option<String>,
    message: Option<String>,
}

impl UserProblemBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UserProblem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](UserProblemBuilder::code)
    /// - [`message`](UserProblemBuilder::message)
    pub fn build(self) -> Result<UserProblem, BuildError> {
        Ok(UserProblem {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
